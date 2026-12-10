# Mùa thi và theme

## Mục tiêu

- Nhiều mùa thi (season). Mỗi mùa có **theme/concept riêng cho toàn bộ giao diện**: bố cục, hình ảnh, phông chữ, cách trình bày, có thể cả từ ngữ. Không chỉ đổi màu.
- **Tái sử dụng và mở rộng được**: thêm mùa mới không phải sửa lõi.

### Hướng thiết kế đề xuất (chưa chốt)

**Dữ liệu**

- Bảng `seasons (id, slug, name, theme_key, starts_at, ends_at, status, settings JSON)`.
- Gắn `season_id` vào `rounds`, `teams`, `students` (hoặc bảng nối `season_participants` nếu dùng lại tài khoản qua mùa).
- Đổi `UNIQUE (round_order)` thành `UNIQUE (season_id, round_order)`; tương tự `teams.name`.
- Dữ liệu mùa cũ giữ nguyên để tra cứu. **Thí sinh xem được các mùa trước** (chốt với chủ dự án 12/2026), mỗi mùa hiển thị bằng theme của chính mùa đó.

**Frontend**

- Tách **lõi** (API, state, logic thi, chống gian lận, đồng hồ) khỏi **theme** (layout, component trình bày, asset, chuỗi hiển thị).
- Mỗi theme là một module `frontend/src/themes/<theme_key>/` cài cùng một interface (ví dụ `Layout`, `LoginPage`, `ExamShell`, `QuestionCard`, `Leaderboard`, `strings`), nạp bằng dynamic import theo `theme_key` của mùa đang hoạt động.
- Theme mặc định dùng cho trang quản trị và làm fallback.

**Backend**

- Endpoint công khai trả mùa hiện tại, ví dụ `GET /api/v1/season/current` (gồm `theme_key`, `settings`).
- Danh sách và chi tiết mùa cho thí sinh xem lại: `GET /api/v1/seasons`, `GET /api/v1/seasons/{slug}` (mỗi mùa có `status`: `upcoming`/`active`/`archived`, `starts_at`, `ends_at`).
- Logic thi không phụ thuộc theme.

## Hiện trạng

**Backend chưa có gì**: không có bảng `seasons`, không có `season_id`, `rounds.round_order` UNIQUE toàn cục (chỉ chứa được một cuộc thi), chưa có `GET /api/v1/season/current`.

**Frontend (skeleton)** đã theo hướng trên:

- `frontend/src/themes/types.ts` định nghĩa `SeasonTheme`: `tokens` (CSS custom properties), `strings`, `ContestantLayout`, `LoginLayout`, `IntroPage` (trang giới thiệu ở `/`). Cần thêm phần tùy biến (ví dụ `QuestionCard`) thì mở rộng interface này và cài trong theme `default`.
- Có hai theme: `default` (giao diện nền, fallback; trang BTC/giám khảo luôn dùng token nền) và `sample-season` (mẫu chỉ đổi màu, phông, bo góc bằng token, còn bố cục và nội dung dùng lại của default; mùa nào cần bố cục khác thì tự cài lại ContestantLayout/LoginLayout/IntroPage).
- Chọn theme theo thứ tự: `?theme=<key>` (xem trước) → `theme_key` từ `GET /api/v1/season/current` (chưa có, nên đang rơi về bước sau) → biến build `VITE_DEFAULT_THEME` → `default`.
- Mùa trước: `/contestant/seasons` (danh sách) và `/contestant/seasons/{slug}` (hiện bằng theme của mùa đó qua `SeasonThemeProvider themeKey=...`). Nội dung chi tiết mùa (vòng, kết quả, bảng xếp hạng) còn là trang giữ chỗ; frontend đã gọi sẵn `GET /api/v1/seasons[/{slug}]` (backend chưa có).
- Thêm mùa: tạo thư mục `frontend/src/themes/<theme_key>/index.tsx` export default một `SeasonTheme`; `registry.ts` tự nhận, không sửa code lõi.

**Giao diện nền (design system)** theo standee seminar của CLB ICON (chốt với chủ dự án 12/2026): nền navy, khối lục giác nhiều lớp, nhấn cyan, gradient xanh dương → tím, kính mờ nhẹ.

- Bảng màu: `#071541` Deep Navy (nền), `#0B1F63` Dark Blue (bề mặt), `#075DEB` Royal Blue và `#7917E8` Purple (gradient nút chính, dải chân trang), `#42D5F5` Cyan (tiêu đề nhấn, số thứ tự, link, mục đang chọn, focus), `#FFFFFF` (chữ). Không lạm dụng glow/gradient; chỉ dùng văn bản có sẵn, không tự thêm nội dung.
- Chữ: Montserrat (tiêu đề, đậm, in hoa giãn chữ như standee) + Be Vietnam Pro (nội dung); tải từ Google Fonts trong `index.html`.
- Token ở `frontend/src/index.css` (`:root, .theme-root`). Theme mùa ghi đè `--color-bg`, `--color-surface`, `--color-text`, `--color-primary`, `--color-brand-1/2`, `--font-*`; gradient, chữ phụ, viền tự suy ra. `sample-season` là ví dụ nền than + cam.
- Component ở `frontend/src/ui/`: `Backdrop` (nền SVG lục giác nhiều lớp, `quiet` cho trang BTC), `Logo` (ảnh `public/logo.png`, logo CLB ICON, nền trong suốt), `HexCard` + `.honeycomb` (ô lục giác đánh số xếp tổ ong; màn hẹp thành card), `Modal` (`<dialog>`), `useToast`, `Loading`, `EmptyState`; class `btn` (`btn-primary` gradient, `btn-ghost`, `btn-danger`, `btn-sm`, `btn-lg`), `card`, `rows`/`row` (số thứ tự trong lục giác; `row-plain` cho hàng không có số), `badge` (`active`, `danger`), `table`, `form`, `kicker`, `hex-rule`, `shell-header/main/footer`, `auth-page`, `exam-shell`.
- Quy tắc khi mỗi mùa một giao diện: thí sinh chọn mùa ở `/contestant/seasons`, trang mùa cũ bọc bằng `SeasonThemeProvider` của chính mùa đó. Component dùng chung (`src/ui/`, `ui.css`, `ui/motion.tsx`) chỉ được dùng token (`var(--color-*)`), không ghi cứng màu; CSS riêng của một mùa nằm trong `src/themes/<key>/`, tên class có tiền tố của mùa (default dùng `dft-`). Hiệu ứng Magic UI bọc trong `ui/motion.tsx` nên cũng theo token của mùa.
- Nội dung trang giới thiệu và chân trang (ô giải thích, thể lệ, tên ảnh, mốc thời gian, khẩu hiệu, dòng giới thiệu, chân trang) do BTC chỉnh ở `/admin/content` (CRUD), đọc qua `GET /api/v1/content` (đề xuất, backend chưa có; lỗi thì dùng mặc định trong `pages/demo.ts`). Mốc thời gian là mục `timeline` có thời điểm; đồng hồ đếm đến mốc kế tiếp chưa qua, hết mốc thì ẩn. Nội dung hiện dùng chung cho mọi mùa; muốn mỗi mùa một bộ thì thêm `season_id` vào bảng nội dung.
- Trang làm bài `.exam-shell`: nền phẳng, không khối trang trí, chữ 17px; có class câu trắc nghiệm (`.choice`) và tự luận (`.essay`).
- Đã kiểm: chữ ≥ 4.5:1 (trắng 17.6:1, chữ phụ 9:1, cyan 10:1, chữ trắng trên Royal Blue 5.6:1 và trên Purple 6.8:1), viền ô nhập 3.7:1, focus ring cyan, `prefers-reduced-motion`, không cuộn ngang ở 390px.
- Xem tất cả: `npm run mock` rồi mở `/dev/ui` (thêm `?theme=sample-season` để xem theme mùa ghi đè).

Câu hỏi mở: [open-decisions.md](open-decisions.md).
