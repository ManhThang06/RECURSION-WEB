use std::io::Cursor;
use std::sync::Arc;

use axum::{
    extract::{Multipart, Path, State},
    response::IntoResponse,
};
use image::ImageFormat;
use serde::Serialize;
use tokio::fs;
use uuid::Uuid;

use admin_shared::{
    error::{AppError, AppResult},
    response::{created_response, ok_response},
    security::AdminUser,
    AppState,
};

#[derive(Serialize)]
pub struct UploadedImageDto {
    pub filename: String,
    pub image_path: String,
    pub content_type: &'static str,
    pub size_bytes: usize,
    pub width: u32,
    pub height: u32,
}

fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name.ends_with(".webp")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        && !name.contains("..")
}

pub async fn upload_image(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    mut multipart: Multipart,
) -> AppResult<impl IntoResponse> {
    let max_bytes = state.config.max_upload_bytes;
    let mut raw_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request("INVALID_MULTIPART", "Dữ liệu multipart không hợp lệ."))?
    {
        if field.name() == Some("file") || raw_bytes.is_none() {
            let data = field.bytes().await.map_err(|_| {
                AppError::bad_request("READ_FILE_FAILED", "Không thể đọc nội dung file tải lên.")
            })?;
            if data.len() > max_bytes {
                return Err(AppError::payload_too_large(
                    "FILE_TOO_LARGE",
                    format!("Dung lượng ảnh vượt quá giới hạn {} bytes.", max_bytes),
                ));
            }
            raw_bytes = Some(data.to_vec());
            break;
        }
    }

    let bytes = raw_bytes.ok_or_else(|| {
        AppError::bad_request("MISSING_FILE", "Thiếu trường 'file' chứa ảnh cần tải lên.")
    })?;

    if bytes.is_empty() {
        return Err(AppError::bad_request("EMPTY_FILE", "File ảnh rỗng."));
    }

    // Kiểm tra magic bytes và chỉ cho phép PNG, JPEG, GIF, WebP
    let format = image::guess_format(&bytes).map_err(|_| {
        AppError::bad_request(
            "UNSUPPORTED_MEDIA_TYPE",
            "File không phải định dạng ảnh hợp lệ (chỉ hỗ trợ PNG, JPEG, GIF, WebP).",
        )
    })?;

    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP
    ) {
        return Err(AppError::bad_request(
            "UNSUPPORTED_MEDIA_TYPE",
            "Định dạng ảnh không được hỗ trợ (chỉ hỗ trợ PNG, JPEG, GIF, WebP).",
        ));
    }

    // Decode và chuyển sang WebP trên blocking thread để không chặn Tokio runtime
    let (webp_bytes, width, height) = tokio::task::spawn_blocking(move || {
        let img = image::load_from_memory_with_format(&bytes, format)
            .map_err(|_| AppError::bad_request("INVALID_IMAGE", "Không thể giải mã nội dung ảnh."))?;

        // Giới hạn chiều rộng/cao tối đa 2048px để tối ưu băng thông & dung lượng trên VPS 2GB
        let img = if img.width() > 2048 || img.height() > 2048 {
            img.thumbnail(2048, 2048)
        } else {
            img
        };

        let (w, h) = (img.width(), img.height());
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::WebP)
            .map_err(|_| AppError::internal("Không thể nén ảnh sang định dạng WebP."))?;

        Ok::<(Vec<u8>, u32, u32), AppError>((buf.into_inner(), w, h))
    })
    .await
    .map_err(|_| AppError::internal("Lỗi xử lý ảnh."))??;

    fs::create_dir_all(&state.config.upload_dir)
        .await
        .map_err(|_| AppError::internal("Không thể tạo thư mục lưu ảnh."))?;

    let filename = format!("{}.webp", Uuid::new_v4());
    let file_path = state.config.upload_dir.join(&filename);
    let size_bytes = webp_bytes.len();

    fs::write(&file_path, webp_bytes)
        .await
        .map_err(|_| AppError::internal("Không thể lưu file ảnh lên ổ đĩa."))?;

    Ok(created_response(UploadedImageDto {
        image_path: format!("/uploads/{filename}"),
        filename,
        content_type: "image/webp",
        size_bytes,
        width,
        height,
    }))
}

pub async fn delete_image(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(filename): Path<String>,
) -> AppResult<impl IntoResponse> {
    if !is_safe_filename(&filename) {
        return Err(AppError::bad_request(
            "INVALID_FILENAME",
            "Tên file ảnh không hợp lệ.",
        ));
    }

    let file_path = state.config.upload_dir.join(&filename);
    match fs::remove_file(&file_path).await {
        Ok(()) => Ok(ok_response(serde_json::json!({
            "deleted": filename
        }))),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(AppError::not_found(
            "IMAGE_NOT_FOUND",
            "Không tìm thấy file ảnh.",
        )),
        Err(_) => Err(AppError::internal("Không thể xóa file ảnh.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, RgbImage};

    #[test]
    fn filename_validation_blocks_path_traversal() {
        assert!(is_safe_filename("550e8400-e29b-41d4-a716-446655440000.webp"));
        assert!(!is_safe_filename("../secret.webp"));
        assert!(!is_safe_filename("nested/file.webp"));
        assert!(!is_safe_filename("file.png"));
        assert!(!is_safe_filename(""));
    }

    #[test]
    fn encodes_image_to_webp() {
        let img = DynamicImage::ImageRgb8(RgbImage::new(8, 8));
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::WebP)
            .expect("should encode WebP");
        let out = buf.into_inner();
        assert!(out.len() > 12);
        assert_eq!(&out[0..4], b"RIFF");
        assert_eq!(&out[8..12], b"WEBP");
    }
}
