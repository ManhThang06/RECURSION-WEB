import { useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router'
import { Modal } from '../../ui'
import { useToast } from '../../ui/toast'
import { questions } from '../demo'

// Trang làm bài: nằm ngoài layout có menu để chạy toàn màn hình. Dùng .exam-shell (nền phẳng, chữ lớn, không khối trang trí).
// Đang dùng dữ liệu mẫu (../demo). Cần nối: lấy đề (GET /rounds/{id}/questions), đồng hồ server (WS /ws/rounds/{id}/timer),
// nộp bài (PUT .../submission), chống gian lận (docs/context/anti-cheat.md).
const DURATION = 45 * 60
const pad = (n: number) => String(n).padStart(2, '0')

export function ExamPage() {
  const { roundId } = useParams()
  const navigate = useNavigate()
  const toast = useToast()
  const [index, setIndex] = useState(0)
  const [answers, setAnswers] = useState<Record<number, string>>({})
  const [left, setLeft] = useState(DURATION)
  const [confirm, setConfirm] = useState(false)

  useEffect(() => {
    const t = setInterval(() => setLeft((s) => Math.max(0, s - 1)), 1000)
    return () => clearInterval(t)
  }, [])

  const q = questions[index]
  const answered = questions.filter((x) => answers[x.id]?.trim()).length
  const set = (value: string) => setAnswers((a) => ({ ...a, [q.id]: value }))

  // Phím tắt: A–D chọn đáp án, ← → chuyển câu (không bắt khi đang gõ tự luận).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLTextAreaElement || e.ctrlKey || e.metaKey || e.altKey) return
      if (e.key === 'ArrowRight') setIndex((i) => Math.min(questions.length - 1, i + 1))
      else if (e.key === 'ArrowLeft') setIndex((i) => Math.max(0, i - 1))
      else if (q.type === 'mcq') {
        const i = 'abcd'.indexOf(e.key.toLowerCase())
        if (i >= 0 && q.choices[i]) setAnswers((a) => ({ ...a, [q.id]: q.choices[i] }))
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [q])

  function submit() {
    setConfirm(false)
    toast('Đã nộp bài', 'success')
    navigate('/contestant')
  }

  return (
    <div className="exam-shell">
      <header className="exam-bar">
        <h1>Vòng {roundId}</h1>
        <span className="muted">Đã trả lời {answered}/{questions.length}</span>
        <span className="spacer" />
        <span className={left < 300 ? 'timer low' : 'timer'} role="timer" aria-label="Thời gian còn lại">
          {pad(Math.floor(left / 60))}:{pad(left % 60)}
        </span>
        <button type="button" className="btn btn-primary btn-sm" onClick={() => setConfirm(true)}>Nộp bài</button>
      </header>

      <main className="exam-body">
        <nav className="qnav" aria-label="Danh sách câu hỏi">
          {questions.map((x, i) => (
            <button
              key={x.id}
              type="button"
              className={`qnav-item${i === index ? ' current' : ''}${answers[x.id]?.trim() ? ' done' : ''}`}
              aria-current={i === index ? 'step' : undefined}
              aria-label={`Câu ${i + 1}${answers[x.id]?.trim() ? ', đã trả lời' : ''}`}
              onClick={() => setIndex(i)}
            >
              {i + 1}
            </button>
          ))}
        </nav>

        <fieldset className="question" key={q.id}>
          <legend className="question-num">Câu {index + 1} · {q.type === 'mcq' ? 'Trắc nghiệm' : 'Tự luận'} · {q.points} điểm</legend>
          <p>{q.text}</p>
          {q.type === 'mcq' ? (
            <div className="choices">
              {q.choices.map((c, i) => (
                <label key={c} className="choice">
                  <input type="radio" name={`q${q.id}`} checked={answers[q.id] === c} onChange={() => set(c)} />
                  <kbd>{'ABCD'[i]}</kbd>
                  <span>{c}</span>
                </label>
              ))}
            </div>
          ) : (
            <textarea className="essay" aria-label="Câu trả lời" value={answers[q.id] ?? ''} onChange={(e) => set(e.target.value)} />
          )}
        </fieldset>

        <div className="exam-actions">
          <button type="button" className="btn" disabled={index === 0} onClick={() => setIndex(index - 1)}>← Câu trước</button>
          <span className="muted">Phím ← → để chuyển câu</span>
          <button type="button" className="btn btn-primary" disabled={index === questions.length - 1} onClick={() => setIndex(index + 1)}>Câu sau →</button>
        </div>
      </main>

      <Modal
        open={confirm}
        onClose={() => setConfirm(false)}
        title="Nộp bài?"
        actions={
          <>
            <button type="button" className="btn btn-ghost" onClick={() => setConfirm(false)}>Làm tiếp</button>
            <button type="button" className="btn btn-primary" onClick={submit}>Nộp bài</button>
          </>
        }
      >
        <p className="muted">
          {answered < questions.length ? `Còn ${questions.length - answered} câu chưa trả lời. ` : ''}Sau khi nộp không sửa được.
        </p>
      </Modal>
    </div>
  )
}
