import { createRoot } from 'react-dom/client'
import App from './App.tsx'
import { startLanguage } from './lang/index.ts'
import './style.css'

const container = document.getElementById('app')
if (container === null) throw new Error('Missing application root.')

startLanguage()
createRoot(container).render(<App />)
