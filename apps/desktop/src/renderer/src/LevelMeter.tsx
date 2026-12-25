export type Dbfs = number | null
export type Levels = [live: Dbfs, peak: Dbfs]

const floor = -60
const ticks = [-60, -48, -36, -24, -12, -6, 0]

function position(level: Dbfs) {
  return Math.max(0, 100 * (1 - (level ?? floor) / floor)) + '%'
}

function reading(level: Dbfs | undefined) {
  if (level === undefined) return '—'
  if (level === null) return '−∞'
  if (level < 0 && level > -0.05) return '< 0.0'
  return level.toFixed(1)
}

export function LevelMeter({ levels, live }: { levels?: Levels, live: boolean }) {
  const peak = levels?.[1]
  const current = live ? levels?.[0] : undefined
  const value = current ?? floor
  return (
    <div className="levels">
      <div className="readings">
        <span>Live <b>{reading(current)}</b> dBFS</span>
        <span>Peak <b>{reading(peak)}</b> dBFS</span>
      </div>
      <div className="scale" aria-hidden="true">
        {ticks.map(tick => <span key={tick} style={{ left: position(tick) }}>{tick}</span>)}
      </div>
      <div className="track" role="meter" aria-label="Microphone input"
        aria-valuemin={floor} aria-valuemax={0} aria-valuenow={Math.max(floor, value)}
        aria-valuetext={current === undefined ? 'Inactive' : current === null ? 'Silence' : reading(current) + ' dBFS'}>
        <div className="fill" style={{ clipPath: 'inset(0 calc(100% - ' + position(value) + ') 0 0)' }} />
        {peak != null && peak >= floor && <i style={{ left: position(peak) }} />}
      </div>
      <div className="clip-warning" role="alert">
        {peak === 0 && 'Clipping risk · Input reached 0 dBFS.'}
      </div>
    </div>
  )
}
