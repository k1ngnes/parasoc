import { isTauri } from '@tauri-apps/api/core'
import { MicrophoneCheck } from './MicrophoneCheck'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

const root = document.getElementById('root')

if (!root) throw new Error('Missing Parasoc renderer root')

const overlay = new URLSearchParams(window.location.search).get('overlay')
const overlayTitle = overlay === 'voice' ? 'Voice overlay' : overlay === 'chat' ? 'Chat overlay' : null

if (overlayTitle) document.title = `Parasoc — ${overlayTitle}`

createRoot(root).render(
  <StrictMode>
    {!overlayTitle && isTauri() ? (
      <MicrophoneCheck />
    ) : (
      <main className={overlayTitle ? 'overlay' : undefined}>
        <h1>{overlayTitle ?? 'Parasoc'}</h1>
      </main>
    )}
  </StrictMode>
)
