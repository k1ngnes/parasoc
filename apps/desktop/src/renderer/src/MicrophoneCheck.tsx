import { Channel, invoke } from '@tauri-apps/api/core'
import { useState } from 'react'
import { LevelMeter, type Dbfs, type Levels } from './LevelMeter'
import './microphone.css'

type Phase = 'idle' | 'opening' | 'recording' | 'ending'
type Result = [milliseconds: number, peak: Dbfs] | null

export function MicrophoneCheck() {
  const [levels, setLevels] = useState<Levels>()
  const [phase, setPhase] = useState<Phase>('idle')
  const [message, setMessage] = useState('Ready to check the default microphone.')
  const [error, setError] = useState('')

  async function start() {
    setError('')
    setMessage('')
    setPhase('opening')
    setLevels(undefined)
    const channel = new Channel<Levels>()
    let listening = true
    channel.onmessage = update => {
      if (!listening) return
      setPhase(current => current === 'opening' ? 'recording' : current)
      setLevels(update)
    }
    try {
      const result = await invoke<Result>('start_check', { levels: channel })
      if (result === null) {
        setLevels(undefined)
        setMessage('Check cancelled. Audio discarded.')
      } else {
        const [ms, peak] = result
        setLevels([null, peak])
        const signal = peak === null ? ' · No signal detected.' : ''
        setMessage((ms / 1000).toFixed(1) + ' s recorded' + signal)
      }
    } catch (reason) {
      setLevels(undefined)
      setError(String(reason))
    } finally {
      listening = false
      setPhase('idle')
    }
  }

  async function end(cancel: boolean) {
    setPhase('ending')
    try {
      await invoke('end_check', { cancel })
    } catch (reason) {
      setError(String(reason))
      setPhase(current => current === 'ending' ? 'recording' : current)
    }
  }

  const active = phase !== 'idle'
  const status = { idle: message, opening: 'Opening microphone…', recording: 'Recording', ending: 'Stopping microphone…' }

  return (
    <main className="mic">
      <section>
        <strong>Parasoc</strong>
        <h1>Microphone check</h1>
        <p>Speak for up to 10 seconds. Switching windows cancels the check.</p>
        <div role="status" className={active ? 'active' : ''}>{status[phase]}</div>
        <LevelMeter levels={levels} live={phase === 'recording'} />
        {error && <p role="alert">{error}</p>}
        {active ? <>
          <button disabled={phase !== 'recording'} onClick={() => end(false)}>Stop</button>
          <button disabled={phase === 'ending'} onClick={() => end(true)}>Cancel</button>
        </> : <button onClick={start}>Start recording</button>}
        <small>Audio stays on this device and is discarded after the check.</small>
      </section>
    </main>
  )
}
