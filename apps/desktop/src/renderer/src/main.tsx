import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

const root = document.getElementById('root')

if (!root) throw new Error('Missing Parasoc renderer root')

createRoot(root).render(
  <StrictMode>
    <main>
      <h1>Parasoc</h1>
    </main>
  </StrictMode>
)
