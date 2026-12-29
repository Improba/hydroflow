import { createRoot } from 'react-dom/client'
import App from './App.tsx'
import './style.css'

const container = document.getElementById('app')
if (container === null) throw new Error('Missing application root.')

createRoot(container).render(<App />)
