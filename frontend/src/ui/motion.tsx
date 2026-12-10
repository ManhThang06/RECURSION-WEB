import { useReducedMotion } from 'motion/react'
import type { ReactNode } from 'react'
import { BlurFade } from '../components/magicui/blur-fade'
import { BorderBeam } from '../components/magicui/border-beam'
import { NumberTicker } from '../components/magicui/number-ticker'

// Bọc component Magic UI (giữ nguyên mã gốc trong components/magicui/) cho hợp theme và prefers-reduced-motion.
// Tailwind chỉ quét components/magicui và file này, nên class Tailwind dùng ở trang phải nằm ở đây.

/** Hiện dần một phần tử trong khối flex cột căn giữa (hero) mà không đổi bố cục. */
export function FadeIn({ delay = 0, inView = false, center = false, children }: { delay?: number; inView?: boolean; center?: boolean; children: ReactNode }) {
  return <BlurFade delay={delay} inView={inView} className={center ? 'flex flex-col items-center self-stretch' : undefined}>{children}</BlurFade>
}

/** Vệt sáng chạy quanh viền thẻ; thẻ cha cần class `beamHost`. */
export const beamHost = 'relative overflow-clip' // cắt vệt sáng trong thẻ để không tạo cuộn ngang
export function Beam() {
  if (useReducedMotion()) return null
  return <BorderBeam size={120} duration={8} colorFrom="var(--color-primary)" colorTo="var(--color-brand-2)" borderWidth={1.5} />
}

/** Số đếm lên một lần khi vào màn hình; giữ màu/chữ của phần tử cha. */
export function Ticker({ value, decimals = 0 }: { value: number; decimals?: number }) {
  if (useReducedMotion()) return <>{value.toFixed(decimals)}</>
  return <NumberTicker value={value} decimalPlaces={decimals} className="text-inherit dark:text-inherit tracking-[inherit]" />
}
