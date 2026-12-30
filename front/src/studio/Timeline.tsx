import { useEffect, useState } from 'react'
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
        <div><h2 id="timeline-title"><Icon name="clock" /> Timeline</h2>
          <span className="muted">{archived ? 'Recorded frames' : 'Study inputs'}</span></div>
        <output htmlFor="timeline-slider" className="frame-clock" aria-label="Selected elapsed time">{count > 0 ? elapsed(index * period) : 'Unavailable'}</output>
      </div>
      {count > 0 ? <>
        <div className="time-controls">
          <div className="time-transport">
            <button type="button" className="icon-button previous" aria-label="Previous saved frame" disabled={index === 0}
              onClick={() => move(index - 1)}><Icon name="step" /></button>
            <button type="button" className="icon-button play-button" aria-label={advances ? 'Pause playback' : 'Play saved frames'}
              disabled={count < 2} onClick={toggle}><Icon name={advances ? 'pause' : 'play'} /></button>
            <button type="button" className="icon-button" aria-label="Next saved frame" disabled={index === last}
              onClick={() => move(index + 1)}><Icon name="step" /></button>
          </div>
          <input type="range" id="timeline-slider" min={0} max={Math.max(1, last)} value={index} disabled={count < 2}
            onChange={event => move(event.currentTarget.valueAsNumber)} aria-label="Saved time"
            aria-valuetext={`${number(index * period)} seconds, frame ${index + 1} of ${count}`} />
        </div>
        <div className="time-labels"><span>0 s</span><span>{archived ? `${index + 1} of ${count} saved frames` : 'Initial state'}</span>
          <span>{archived ? `${number(last * period)} s` : '0 s'}</span></div>
      </> : <p className="timeline-note">{archived ? 'This archive contains no recorded field frames.' : 'This study has no initial water field or recorded frames.'}</p>}
    </section>
  )
}
