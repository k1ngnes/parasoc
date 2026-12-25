import { Channel, invoke } from '@tauri-apps/api/core'
import { useState } from 'react'
import './microphone.css'

type Phase = 'idle' | 'opening' | 'recording' | 'ending'
type Result = [milliseconds: number, peak: number] | null

export function MicrophoneCheck() {
  const [phase, setPhase] = useState<Phase>('idle')
  const [message, setMessage] = useState('Ready to check the default microphone.')
  const [error, setError] = useState('')

  async function start() {
    setError('')
    setMessage('')
    setPhase('opening')
    const ready = new Channel<void>()
    ready.onmessage = () => setPhase(current => current === 'opening' ? 'recording' : current)
    try {
      const result = await invoke<Result>('start_check', { ready })
      if (result === null) {
        setMessage('Check cancelled. Audio discarded.')
      } else {
        const [ms, peak] = result
        const signal = peak === 0 ? 'No measurable signal. Check your input volume.' : 'Peak level ' + peak + '%'
        setMessage((ms / 1000).toFixed(1) + ' s recorded · ' + signal)
      }
    } catch (reason) {
      setError(String(reason))
    } finally {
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
