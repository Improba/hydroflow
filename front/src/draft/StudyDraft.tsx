import { useCallback, useEffect, useState } from 'react'
import { Icon } from '../studio/Icon.tsx'
import type { IconName } from '../studio/Icon.tsx'
import { errorMessage } from '../studio/api.ts'
import { draftHref, lastDraft, screenFeatures } from '../studio/screens.ts'
import { Message } from '../studio/ui.tsx'
import { DraftSession, resumeStep, stepNames, stepOf } from './draft.ts'
import type { AnswerName, StepName } from './draft.ts'
import { DraftMap } from './DraftMap.tsx'
import { DraftContext, Value } from './fields.tsx'
import type { Aim, Draft, Entry } from './fields.tsx'
import { RunResult, RunStep } from './run.tsx'
import { stepPanels } from './steps.tsx'
import { texts } from './texts.ts'
import '../prepare/prepare.css'
import './draft.css'

const icons: Record<StepName, IconName> = { ground: 'layers', water: 'droplet', friction: 'relief', question: 'pin', run: 'bolt' }
const t = texts.page

/** All the state of the screen. The answers themselves stay on the server. */
function useSession(id: string | undefined) {
  const [session] = useState(() => new DraftSession())
  const [view, setView] = useState(session.view)
  const [entries, setEntries] = useState<Draft['entries']>({})
  const [aim, setAim] = useState<Aim | null>(null)
  const [pending, setPending] = useState(0)
  const [notice, setNotice] = useState('')
  const [problem, setProblem] = useState('')

  const tell = useCallback((answers: AnswerName[], lost = '') =>
    setNotice(`${t.changed(answers.map(name => texts.answers[name]).join(', '))} ${lost}`), [])
  const reread = useCallback(async (draft = session.view?.draft_id) => {
    if (!draft) return
    try {
      const changed = await session.read(draft)
      setView(session.view)
      if (changed) tell(changed)
    } catch (error) { if (!session.view) setProblem(errorMessage(error)) }
  }, [session, tell])
  useEffect(() => { if (id && session.view?.draft_id !== id) void reread(id) }, [id, session, reread])
  useEffect(() => {
    const look = () => void reread()
    window.addEventListener('focus', look)
    return () => window.removeEventListener('focus', look)
  }, [reread])

  const enter = (answer: AnswerName, entry?: Entry) => setEntries(previous => ({ ...previous, [answer]: entry }))
  async function save(answer: AnswerName, value: unknown, entry?: Entry) {
    setPending(count => count + 1)
    const outcome = await session.answer({ [answer]: value ?? null })
    setPending(count => count - 1)
    setView(session.view)
    if (outcome.kind === 'refused') enter(answer, { typed: {}, ...entry, message: outcome.message })
    else if (outcome.kind === 'changed') {
      enter(answer)
      tell(outcome.answers, t.lost)
    // Keep what the person typed in the meantime.
    } else if (entry) setEntries(previous => previous[answer]?.typed === entry.typed ? { ...previous, [answer]: undefined } : previous)
    return outcome.kind === 'saved'
  }
  return { draft: { session, view, entries, enter, save, reread, aim, setAim }, notice, setNotice, problem, busy: pending > 0 }
}

export function StudyDraft({ id, step: asked, run }: { id?: string; step?: string; run?: string }) {
  const { draft, notice, setNotice, problem, busy } = useSession(id)
  const { view } = draft
  const [focus, setFocus] = useState<string>()
  const step = stepNames.find(name => name === asked) ?? resumeStep(view)
  const current = view?.draft_id
  // The first answer makes the draft. Its address then opens it again at this step.
  useEffect(() => {
    if (!current) return
    lastDraft(current)
    if (!id || !asked) window.location.replace(draftHref(current, step))
  }, [current, id, asked, step])
  useEffect(() => {
    const target = focus && document.getElementById(`answer-${focus}`)
    if (target) target.focus()
  }, [focus, step])
  function go(next: StepName, answer?: string) {
    draft.setAim(null)
    setFocus(answer)
    window.location.hash = draftHref(current ?? '', next)
  }
  const Panel = step === 'run' ? null : stepPanels[step]
  const following = stepNames[stepNames.indexOf(step) + 1]
  const complete = (name: StepName) => !!view && name !== 'run' && !view.missing.some(item => stepOf(item.answer) === name)

  if (problem || (id && !view)) return <main id="main" className="study-page" data-catalogue={screenFeatures.draft}>
    <Message title={problem ? t.unreadable : t.opening} error={!!problem} loading={!problem}><p>{problem}</p></Message></main>
  return <DraftContext value={draft}><main id="main" className="study-page prepare-page draft-page" data-catalogue={screenFeatures.draft}>
    <div className="study-heading">
      <div className="breadcrumbs"><a href="#/">{t.back}</a><Icon name="chevron" /> {t.title}</div>
      <div className="preparation draft-title">
        <Value answer="name" label={t.name} hint={view?.answers.name ? undefined : t.nameHint} text />
        <p role="status">{busy ? t.saving : t.saved}</p>
      </div>
      {notice && <div className="draft-notice" role="alert"><p>{notice}</p>
        <button type="button" className="button" onClick={() => setNotice('')}>{t.understood}</button></div>}
    </div>
    <div className="instrument">
      <aside className="study-tree"><nav className="prep-steps" aria-label={t.title}>
        {stepNames.map(name => <button key={name} className="tree-item" type="button" aria-current={name === step ? 'step' : undefined} onClick={() => go(name)}>
          <Icon name={complete(name) ? 'check' : icons[name]} />{texts.steps[name].title}</button>)}
      </nav></aside>
      <DraftMap />
      {run ? <RunResult key={run} run={run} /> : <aside className="inspector preparation" aria-labelledby="draft-question">
        <div className="editor-scroll" key={step}>
          <h2 id="draft-question">{texts.steps[step].question}</h2>
          {Panel ? <Panel /> : <RunStep go={go} />}
        </div>
        {following && <div className="prep-next"><button type="button" className={complete(step) ? 'button primary' : 'button'} onClick={() => go(following)}>
          {t.next}{texts.steps[following].title} <Icon name="arrow" /></button></div>}
      </aside>}
    </div>
  </main></DraftContext>
}
