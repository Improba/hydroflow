import { useEffect, useState } from 'react'
import { t } from '../lang/index.ts'
import { Icon } from './Icon.tsx'
import { number } from './grid.ts'

function elapsed(seconds: number) {
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor(seconds / 60) % 60
  const parts = [hours, minutes, seconds % 60].map(value => value.toString().padStart(2, '0'))
  return parts.join(':')
}

export function Timeline({ index, choose, count, period, ready, archived }: {
  index: number; choose: (index: number) => void; count: number; period: number; ready: boolean; archived: boolean
}) {
  const { timeline: s } = t().workspace
  const [playing, setPlaying] = useState(false)
  const last = Math.max(0, count - 1)
  const advances = playing && index < last
  useEffect(() => {
    if (!advances || !ready) return
    const timer = setTimeout(() => choose(index + 1), 650)
    return () => clearTimeout(timer)
  }, [advances, ready, choose, index])

  function move(frame: number) {
    setPlaying(false)
    choose(frame)
  }

  function toggle() {
    if (index === last) {
      choose(0)
      setPlaying(true)
    } else {
      setPlaying(!advances)
    }
  }

  return (
    <section className="timeline" aria-labelledby="timeline-title">
      <div className="timeline-heading">
        <div><h2 id="timeline-title"><Icon name="clock" /> {s.title}</h2>
          <span className="muted">{archived ? s.recorded : s.inputs}</span></div>
        <output htmlFor="timeline-slider" className="frame-clock" aria-label={s.clock}>{count > 0 ? elapsed(index * period) : t().common.unavailable}</output>
      </div>
      {count > 0 ? <>
        <div className="time-controls">
          <div className="time-transport">
            <button type="button" className="icon-button previous" aria-label={s.previous} disabled={index === 0}
              onClick={() => move(index - 1)}><Icon name="step" /></button>
            <button type="button" className="icon-button play-button" aria-label={advances ? s.pause : s.play}
              disabled={count < 2} onClick={toggle}><Icon name={advances ? 'pause' : 'play'} /></button>
            <button type="button" className="icon-button" aria-label={s.next} disabled={index === last}
              onClick={() => move(index + 1)}><Icon name="step" /></button>
          </div>
          <input type="range" id="timeline-slider" min={0} max={Math.max(1, last)} value={index} disabled={count < 2}
            onChange={event => move(event.currentTarget.valueAsNumber)} aria-label={s.time}
            aria-valuetext={s.value(number(index * period), index + 1, count)} />
        </div>
        <div className="time-labels"><span>0 s</span><span>{archived ? s.frame(index + 1, count) : s.initial}</span>
          <span>{archived ? `${number(last * period)} s` : '0 s'}</span></div>
      </> : <p className="timeline-note">{archived ? s.noFrames : s.noInitial}</p>}
    </section>
  )
}
