import { useQuery } from '@tanstack/react-query'
import { useParams } from 'react-router'
import { getSeason, type Season } from '../../api/season'
import { SeasonThemeProvider, useSeasonTheme } from '../../themes/ThemeProvider'
import { Loading } from '../../ui'
import { Placeholder } from '../Placeholder'

/** Xem lại một mùa đã qua, hiển thị bằng chính theme của mùa đó. */
export function SeasonArchivePage() {
  const { slug = '' } = useParams()
  const { data: season, isLoading, error } = useQuery({ queryKey: ['season', slug], queryFn: () => getSeason(slug) })

  if (isLoading) return <Loading />
  if (error || !season)
    return <p className="center error" role="alert">{error?.message ?? 'Không tìm thấy mùa thi.'}</p>
  return (
    <SeasonThemeProvider themeKey={season.theme_key}>
      <ArchiveContent season={season} />
    </SeasonThemeProvider>
  )
}

function ArchiveContent({ season }: { season: Season }) {
  const { ContestantLayout } = useSeasonTheme()
  return (
    <ContestantLayout>
      <Placeholder
        title={season.name}
        note="Vòng thi, đề đã công bố, kết quả và bảng xếp hạng của mùa này: chưa làm (backend chưa lọc dữ liệu theo mùa)."
      />
    </ContestantLayout>
  )
}
