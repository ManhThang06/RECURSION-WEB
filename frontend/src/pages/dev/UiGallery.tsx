import { useState } from 'react'
import { Backdrop, EmptyState, HexCard, Loading, Logo, Modal } from '../../ui'
import { useToast } from '../../ui/toast'

/**
 * Bảng mẫu giao diện nền, chỉ có khi chạy dev/mock: http://localhost:5173/dev/ui
 * Xem cùng theme mùa: /dev/ui?theme=sample-season
 */
export function UiGallery() {
  const [open, setOpen] = useState(false)
  const toast = useToast()

  return (
    <div className="layered">
      <Backdrop />
      <header className="shell-header">
        <span className="brand"><Logo plain />Recursion</span>
        <span className="mono muted">/dev/ui</span>
      </header>
      <main className="shell-main gallery">
        <section>
          <h2 className="meta">Chữ</h2>
          <h1>Vòng 2 · Tăng tốc</h1>
          <p>Montserrat cho tiêu đề, Be Vietnam Pro cho nội dung. <span className="accent">Chữ nhấn cyan</span>, <span className="muted">chữ phụ</span>, <a href="#links">liên kết</a>.</p>
          <p className="kicker">Seminar</p>
          <div className="hex-rule" aria-hidden="true"><span /></div>
        </section>

        <section>
          <h2 className="meta">Nút</h2>
          <div className="cluster">
            <button type="button" className="btn btn-primary">Nộp bài</button>
            <button type="button" className="btn">Lưu nháp</button>
            <button type="button" className="btn btn-ghost">Huỷ</button>
            <button type="button" className="btn btn-danger">Xoá đội</button>
            <button type="button" className="btn btn-sm">Xuất CSV</button>
            <button type="button" className="btn btn-primary" disabled>Đã khoá</button>
          </div>
        </section>

        <section className="gallery-split">
          <form className="form" onSubmit={(e) => e.preventDefault()}>
            <h2 className="meta">Form</h2>
            <label>Họ tên<input defaultValue="Nguyễn Văn A" /></label>
            <label>
              MSSV
              <input defaultValue="5240003" aria-invalid="true" aria-describedby="mssv-err" />
              <span id="mssv-err" className="hint error">Cần 8 chữ số</span>
            </label>
            <label>Vòng<select><option>Vòng 1 · Khởi động</option><option>Vòng 2 · Tăng tốc</option></select></label>
            <label><input type="checkbox" defaultChecked /> Gửi email cho thí sinh</label>
            <p className="alert error" role="alert">Sai MSSV hoặc mật khẩu</p>
            <button type="submit" className="btn btn-primary btn-block">Tạo tài khoản</button>
          </form>
          <div>
            <h2 className="meta">Danh sách vòng + nhãn</h2>
            <ol className="rows">
              <li className="row">
                <span className="row-index">01</span>
                <div><p className="row-title">Vòng 1 · Khởi động</p><p className="row-sub">08/12 17:50 → 08/12 18:50</p></div>
                <div className="row-end"><span className="badge">Đã kết thúc</span></div>
              </li>
              <li className="row">
                <span className="row-index">02</span>
                <div><p className="row-title">Vòng 2 · Tăng tốc</p><p className="row-sub">10/12 17:35 → 10/12 18:50</p></div>
                <div className="row-end"><span className="badge active">Đang diễn ra</span><button type="button" className="btn btn-primary btn-sm">Vào thi</button></div>
              </li>
              <li className="row">
                <span className="row-index">03</span>
                <div><p className="row-title">Chung kết · Truyền tin</p><p className="row-sub">12/12 17:50 → chưa định</p></div>
                <div className="row-end"><span className="badge danger">2 vi phạm</span></div>
              </li>
            </ol>
            <div className="cluster" style={{ marginTop: 16 }}>
              <button type="button" className="btn btn-sm" onClick={() => setOpen(true)}>Mở modal</button>
              <button type="button" className="btn btn-sm" onClick={() => toast('Đã lưu nháp lúc 17:42')}>Toast</button>
              <button type="button" className="btn btn-sm" onClick={() => toast('Đã nộp bài', 'success')}>Toast thành công</button>
              <button type="button" className="btn btn-sm" onClick={() => toast('Mất kết nối máy chủ', 'error')}>Toast lỗi</button>
            </div>
          </div>
        </section>

        <section>
          <h2 className="meta">Thẻ lục giác</h2>
          <div className="honeycomb">
            {['Giao tiếp', 'Làm việc nhóm', 'Tư duy phản biện', 'Quản lý thời gian'].map((t, i) => (
              <HexCard key={t} number={String(i + 1).padStart(2, '0')} title={t} />
            ))}
          </div>
        </section>

        <section>
          <h2 className="meta">Bảng</h2>
          <div className="table-wrap">
            <table className="table">
              <thead>
                <tr><th scope="col">Hạng</th><th scope="col">Đội</th><th scope="col" className="num">Trắc nghiệm</th><th scope="col" className="num">Tự luận</th><th scope="col" className="num">Tổng</th></tr>
              </thead>
              <tbody>
                <tr><td className="mono">1</td><td>Đội Đệ Quy</td><td className="num">48.00</td><td className="num">44.50</td><td className="num">92.50</td></tr>
                <tr><td className="mono">2</td><td>Đội Con Trỏ</td><td className="num">46.00</td><td className="num">42.00</td><td className="num">88.00</td></tr>
                <tr><td className="mono">3</td><td>Đội Ngăn Xếp</td><td className="num">40.00</td><td className="num">31.25</td><td className="num">71.25</td></tr>
              </tbody>
            </table>
          </div>
        </section>

        <section className="gallery-split">
          <div><h2 className="meta">Đang tải</h2><Loading /></div>
          <div><h2 className="meta">Trống</h2><EmptyState title="Chưa có bài nộp">Bài sẽ hiện ở đây khi vòng thi đóng.</EmptyState></div>
        </section>

        <section>
          <h2 className="meta">Trang làm bài (.exam-shell)</h2>
          <div className="exam-shell panel" style={{ minHeight: 0, overflow: 'hidden' }}>
            <div className="exam-bar" style={{ position: 'static' }}>
              <h1>Vòng 2 · Tăng tốc</h1>
              <span className="mono muted">Câu 1/20</span>
              <span className="spacer" />
              <span className="timer" aria-label="Thời gian còn lại">42:17</span>
              <button type="button" className="btn btn-primary btn-sm">Nộp bài</button>
            </div>
            <div className="exam-body">
              <fieldset className="question">
                <legend className="question-num">Câu 1 · Trắc nghiệm · 2 điểm</legend>
                <p>Độ phức tạp thời gian của tìm kiếm nhị phân trên mảng đã sắp xếp có n phần tử là gì?</p>
                <div className="choices">
                  {['O(n)', 'O(log n)', 'O(n log n)', 'O(1)'].map((c, i) => (
                    <label key={c} className="choice">
                      <input type="radio" name="q1" defaultChecked={i === 1} />
                      <kbd>{'ABCD'[i]}</kbd>
                      <span>{c}</span>
                    </label>
                  ))}
                </div>
              </fieldset>
              <div className="question">
                <label className="field">
                  <span className="question-num">Câu 2 · Tự luận · 10 điểm</span>
                  <span>Giải thích đệ quy là gì và cho một ví dụ.</span>
                  <textarea className="essay" />
                </label>
              </div>
            </div>
          </div>
        </section>
      </main>

      <Modal
        open={open}
        onClose={() => setOpen(false)}
        title="Nộp bài vòng 2?"
        actions={
          <>
            <button type="button" className="btn btn-ghost" onClick={() => setOpen(false)}>Làm tiếp</button>
            <button type="button" className="btn btn-primary" onClick={() => (setOpen(false), toast('Đã nộp bài', 'success'))}>Nộp bài</button>
          </>
        }
      >
        <p className="text-2">Còn 2 câu chưa trả lời. Sau khi nộp không sửa được.</p>
      </Modal>
    </div>
  )
}
