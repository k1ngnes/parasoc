import { Channel, invoke } from '@tauri-apps/api/core'
import { useRef, useState } from 'react'
import { LevelMeter, type Dbfs, type Levels } from './LevelMeter'
import './microphone.css'

type Phase = 'idle' | 'opening' | 'recording' | 'ending' | 'transcribing' | 'cancelling'
type Result = [milliseconds: number, peak: Dbfs, text: string | null] | null

export function MicrophoneCheck() {
  const discarded = useRef(false)
  const [levels, setLevels] = useState<Levels>()
  const [phase, setPhase] = useState<Phase>('idle')
  const [message, setMessage] = useState('Ready · Default microphone')
  const [transcript, setTranscript] = useState('')
  const [language, setLanguage] = useState<'en' | 'ru'>('en')
  const [speech, setSpeech] = useState(false)
  const [error, setError] = useState('')

  async function start(transcribe: boolean) {
    discarded.current = false
    setTranscript('')
    setSpeech(transcribe)
    setError('')
    setMessage('')
    setPhase('opening')
    setLevels(undefined)
    const channel = new Channel<Levels | null>()
    let listening = true
    channel.onmessage = update => {
      if (!listening) return
      if (update === null) {
        setPhase(current => current === 'cancelling' ? current : 'transcribing')
        return
      }
      setPhase(current => current === 'opening' ? 'recording' : current)
      setLevels(update)
    }
    try {
      const result = await invoke<Result>('start_check', {
        levels: channel,
        language: transcribe ? language : null
      })
      if (discarded.current || result === null) {
        setLevels(undefined)
        setMessage('Cancelled. Audio discarded.')
      } else {
        const [ms, peak, text] = result
        setLevels([null, peak])
        setTranscript(text ?? '')
        const signal = text === '' ? ' · No speech detected.' : peak === null ? ' · No signal detected.' : ''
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
    if (cancel) discarded.current = true
    setPhase(cancel ? 'cancelling' : 'ending')
    try {
      await invoke('end_check', { cancel })
    } catch (reason) {
      setError(String(reason))
      setPhase(current => current === 'ending' || current === 'cancelling' ? phase : current)
    }
  }

  const active = phase !== 'idle'
  const status = {
    idle: message,
    opening: 'Opening microphone…',
    recording: 'Recording',
    ending: 'Stopping microphone…',
    transcribing: 'Transcribing locally…',
    cancelling: 'Cancelling…'
  }

  return (
    <main className="mic">
      <section>
        <strong>Parasoc</strong>
        <h1>Local transcription</h1>
        <p>Speak for up to 10 seconds. Switching windows cancels recording or transcription.</p>
        <fieldset className="language" disabled={active}>
          <legend>Spoken language</legend>
          <label>
            <input type="radio" name="language" value="en" checked={language === 'en'}
              onChange={() => setLanguage('en')} />
            <span>English</span>
          </label>
          <label>
            <input type="radio" name="language" value="ru" checked={language === 'ru'}
              onChange={() => setLanguage('ru')} />
            <span lang="ru">Русский</span>
          </label>
        </fieldset>
        <div role="status" className={active && phase !== 'transcribing' ? 'active' : ''}>{status[phase]}</div>
        <LevelMeter levels={levels} live={phase === 'recording'} />
        {error && <p role="alert">{error}</p>}
        {transcript && <div className="transcript"><strong>Transcript</strong><p>{transcript}</p></div>}
        <div className="controls">
          {active ? <>
            {phase !== 'transcribing' && phase !== 'cancelling' &&
              <button disabled={phase !== 'recording'} onClick={() => end(false)}>
                {speech ? 'Stop and transcribe' : 'Stop'}
              </button>}
            <button disabled={phase === 'cancelling'} onClick={() => end(true)}>Cancel</button>
          </> : <>
            <button onClick={() => start(true)}>Record and transcribe</button>
            <button onClick={() => start(false)}>Microphone check</button>
            {transcript && <button onClick={() => setTranscript('')}>Clear text</button>}
          </>}
        </div>
        <small>Audio stays in memory on this device. The microphone check only measures levels. Nothing is sent to chat.</small>
      </section>
    </main>
  )
}
