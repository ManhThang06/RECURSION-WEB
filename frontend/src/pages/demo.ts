// Dữ liệu mẫu để duyệt giao diện. Thay bằng gọi API khi backend có (xem API.md); đừng import từ code chạy thật.
export const questions = [
  { id: 1, type: 'mcq' as const, points: 2, text: 'Độ phức tạp thời gian của tìm kiếm nhị phân trên mảng đã sắp xếp có n phần tử là gì?', choices: ['O(n)', 'O(log n)', 'O(n log n)', 'O(1)'] },
  { id: 2, type: 'mcq' as const, points: 2, text: 'Cấu trúc dữ liệu nào hoạt động theo nguyên tắc vào sau ra trước (LIFO)?', choices: ['Hàng đợi', 'Ngăn xếp', 'Cây nhị phân', 'Bảng băm'] },
  { id: 3, type: 'mcq' as const, points: 2, text: 'Giao thức nào dùng để truyền trang web có mã hoá?', choices: ['HTTP', 'FTP', 'HTTPS', 'SMTP'] },
  { id: 4, type: 'mcq' as const, points: 2, text: 'Đệ quy cần có thành phần nào để không lặp vô hạn?', choices: ['Biến toàn cục', 'Điều kiện dừng', 'Vòng lặp for', 'Con trỏ null'] },
  { id: 5, type: 'essay' as const, points: 10, text: 'Giải thích đệ quy là gì và cho một ví dụ.', choices: [] as string[] },
]

export const leaderboard = [
  { rank: 1, team: 'Đội Đệ Quy', mcq: 48, essay: 44.5 },
  { rank: 2, team: 'Đội Con Trỏ', mcq: 46, essay: 42 },
  { rank: 3, team: 'Đội Ngăn Xếp', mcq: 40, essay: 31.25 },
  { rank: 4, team: 'Đội Hàng Đợi', mcq: 38, essay: 33 },
  { rank: 5, team: 'Đội Cây Nhị Phân', mcq: 36, essay: 30.5 },
]

export const myResults = [
  { round: 'Vòng 1 · Khởi động', mcq: 16, essay: 12, published: true },
  { round: 'Vòng 2 · Tăng tốc', mcq: null, essay: null, published: false },
]

export const teams = [
  { id: 1, name: 'Đội Đệ Quy', members: 3, round: 'Vòng 2', status: 'Đã đăng nhập' },
  { id: 2, name: 'Đội Con Trỏ', members: 3, round: 'Vòng 2', status: 'Chưa đăng nhập' },
  { id: 3, name: 'Đội Ngăn Xếp', members: 2, round: 'Vòng 2', status: 'Đã đăng nhập' },
  { id: 4, name: 'Đội Hàng Đợi', members: 3, round: 'Vòng 1', status: 'Chưa đăng nhập' },
]

export const adminRounds = [
  { id: 1, name: 'Vòng 1 · Khởi động', type: 'Trắc nghiệm', time: '08/12 17:50', status: 'finished' as const, published: true },
  { id: 2, name: 'Vòng 2 · Tăng tốc', type: 'Trắc nghiệm + tự luận', time: '10/12 17:35', status: 'running' as const, published: false },
  { id: 3, name: 'Chung kết · Truyền tin', type: 'Truyền tin', time: '12/12 17:50', status: 'scheduled' as const, published: false },
]

export const essays = [
  { id: 1, team: 'Đội Đệ Quy', question: 'Giải thích đệ quy là gì và cho một ví dụ.', answer: 'Đệ quy là kỹ thuật một hàm tự gọi lại chính nó với bài toán nhỏ hơn cho đến khi gặp điều kiện dừng. Ví dụ tính giai thừa: n! = n × (n−1)!, dừng khi n = 0.', graded: false },
  { id: 2, team: 'Đội Con Trỏ', question: 'Giải thích đệ quy là gì và cho một ví dụ.', answer: 'Đệ quy là khi hàm gọi chính nó. Ví dụ dãy Fibonacci: f(n) = f(n−1) + f(n−2).', graded: true },
  { id: 3, team: 'Đội Ngăn Xếp', question: 'Giải thích đệ quy là gì và cho một ví dụ.', answer: 'Đệ quy là cách giải bài toán bằng việc chia nhỏ nó thành các bài toán con giống hệt.', graded: false },
]

export const violations = [
  { time: '17:52:10', mssv: '52400036', team: 'Đội Đệ Quy', event: 'Chuyển tab' },
  { time: '17:55:41', mssv: '52400112', team: 'Đội Ngăn Xếp', event: 'Thoát toàn màn hình' },
  { time: '18:01:03', mssv: '52400036', team: 'Đội Đệ Quy', event: 'Chuyển tab' },
]

// Nội dung trang giới thiệu (giữ chỗ để BTC thay bằng nội dung thật). Thể lệ lấy từ docs/context/exam-flow.md và anti-cheat.md.
export const introRules = [
  ['Tài khoản', 'BTC cấp tài khoản và gửi qua email. Đăng nhập lần đầu phải đổi mật khẩu.'],
  ['Thời gian', 'Mỗi vòng có giờ mở và giờ đóng. Đồng hồ tính theo máy chủ, hết giờ hệ thống tự nộp bài.'],
  ['Hình thức', 'Trắc nghiệm chấm tự động. Tự luận gõ trực tiếp trên hệ thống, điểm là trung bình của các giám khảo.'],
  ['Một phiên đăng nhập', 'Mỗi tài khoản chỉ đăng nhập được trên một thiết bị tại một thời điểm.'],
  ['Chống gian lận', 'Hệ thống ghi nhận khi chuyển tab hoặc thoát toàn màn hình. Thứ tự câu hỏi và đáp án được xáo trộn.'],
  ['Kết quả', 'Điểm trắc nghiệm được ẩn đến khi BTC công bố.'],
]

export const gallery = ['Vòng 1 · 2025', 'Chung kết · 2025', 'Trao giải · 2025', 'Khai mạc · 2024', 'Vòng 2 · 2024']

// Nội dung mặc định của trang giới thiệu khi chưa có dữ liệu BTC (BTC chỉnh ở /admin/content).
export const introFacts = [
  ['Trắc nghiệm', 'Chấm tự động, điểm ẩn đến khi BTC công bố.'],
  ['Tự luận', 'Gõ trực tiếp trên hệ thống, điểm là trung bình của các giám khảo.'],
  ['Thi theo đội', 'Mỗi đội nộp một bài cho mỗi câu hỏi.'],
  ['Nhiều vòng', 'Mỗi vòng có giờ mở và giờ đóng riêng.'],
  ['Tính giờ', 'Đồng hồ theo máy chủ, hết giờ hệ thống tự nộp bài.'],
  ['Công bằng', 'Thứ tự câu hỏi và đáp án được xáo trộn.'],
  ['Giám sát', 'Ghi nhận khi chuyển tab hoặc thoát toàn màn hình.'],
  ['Xếp hạng', 'Theo dõi thứ hạng các đội qua bảng xếp hạng.'],
]
export const introTexts = {
  tagline: 'Cuộc thi kiến thức tổng hợp của CLB ICON',
  lead: 'Giới thiệu cuộc thi, đối tượng tham gia, giải thưởng.',
  footer_org: 'CLB học thuật ICON',
  footer_unit: 'Khoa Công nghệ thông tin, Đại học Tôn Đức Thắng',
}
