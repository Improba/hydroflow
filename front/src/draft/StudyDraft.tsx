import { useEffect, useState, useSyncExternalStore } from 'react'
import { Icon } from '../studio/Icon.tsx'
import type { IconName } from '../studio/Icon.tsx'
import { errorMessage } from '../studio/api.ts'
import { plain, t as texts } from '../lang/index.ts'
import { draftHref, lastDraft, screenFeatures } from '../studio/screens.ts'
import { Message } from '../studio/ui.tsx'
import { DraftSession, resumeStep, stepNames, stepOf } from './draft.ts'
import type { AnswerName, StepName } from './draft.ts'
import { DraftMap } from './DraftMap.tsx'
import { DraftContext, Value } from './fields.tsx'
import type { Aim } from './fields.tsx'
import { RunResult, RunStep } from './run.tsx'
import { stepPanels } from './steps.tsx'
import '../prepare/prepare.css'
import './draft.css'

const icons: Record<StepName, IconName> = { ground: 'layers', water: 'droplet', friction: 'relief', question: 'pin', run: 'bolt' }

/** Follows the session. What is saved stays on the server. */
function useSession(id: string | undefined) {
  const [session] = useState(() => new DraftSession())
  useSyncExternalStore(session.subscribe, () => session.tick)
  const [aim, setAim] = useState<Aim | null>(null)
  const [problem, setProblem] = useState('')
  useEffect(() => {
    if (id && session.view?.draft_id !== id) session.read(id).catch((error: unknown) => setProblem(errorMessage(error)))
  }, [id, session])
  useEffect(() => {
    const look = () => { if (session.view) session.read(session.view.draft_id).catch(() => undefined) }
    const leave = (event: BeforeUnloadEvent) => { if (!session.settled) event.preventDefault() }
    window.addEventListener('focus', look)
    window.addEventListener('beforeunload', leave)
    return () => {
      window.removeEventListener('focus', look)
      window.removeEventListener('beforeunload', leave)
    }
  }, [session])
  const { view, entries } = session
  return { draft: { session, view, entries, aim, setAim }, problem }
}

export function StudyDraft({ id, step: asked, run }: { id?: string; step?: string; run?: string }) {
  const { draft, problem } = useSession(id)
  const { session, view, entries } = draft
  const { page: t, steps, answers: answerNames } = texts().draft
  const names = (answers: AnswerName[]) => answers.map(name => answerNames[name]).join(', ')
  const [focus, setFocus] = useState<string>()
  const step = stepNames.find(name => name === asked) ?? resumeStep(view)
  const current = view?.draft_id
  // The first answer makes the draft. Its address then opens it again at this step.
  useEffect(() => {
    if (!current) return
    lastDraft(`${current}/${step}`)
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
  const complete = (name: StepName) => !!view && name !== 'run'
    && ![...view.missing.map(item => item.answer), ...Object.keys(entries)].some(answer => stepOf(answer) === name)

  if (problem || (id && !view)) return <main id="main" className="study-page" data-catalogue={screenFeatures.draft}>
    <Message title={problem ? t.unreadable : t.opening} error={!!problem} loading={!problem}><p>{problem && plain(problem)}</p></Message></main>
  return <DraftContext value={draft}><main id="main" className="study-page prepare-page draft-page" data-catalogue={screenFeatures.draft}>
    <div className="study-heading">
      <div className="breadcrumbs"><a href="#/">{t.back}</a><Icon name="chevron" /> {t.title}</div>
      {!run && <div className="preparation draft-title">
        <Value answer="name" label={t.name} hint={view?.answers.name ? undefined : t.nameHint} text />
        <p role="status">{session.settled ? t.saved : session.unsaved.length ? t.unsaved(names(session.unsaved)) : t.saving}</p>
      </div>}
      {session.changed && <div className="draft-notice" role="alert"><p>{t.changed(names(session.changed))}</p>
        <button type="button" className="button" onClick={() => session.understood()}>{t.understood}</button></div>}
    </div>
    <div className="instrument">
      <aside className="study-tree"><nav className="prep-steps" aria-label={t.title}>
        {stepNames.map(name => <button key={name} className="tree-item" type="button" aria-current={name === step ? 'step' : undefined} onClick={() => go(name)}>
          <Icon name={complete(name) ? 'check' : icons[name]} />{steps[name].title}</button>)}
      </nav></aside>
      {run ? <RunResult key={run} run={run} /> : <><DraftMap /><aside className="inspector preparation" aria-labelledby="draft-question">
        <div className="editor-scroll" key={step}>
          <h2 id="draft-question">{steps[step].question}</h2>
          {Panel ? <Panel /> : <RunStep go={go} />}
        </div>
        {following && <div className="prep-next"><button type="button" className={complete(step) ? 'button primary' : 'button'} onClick={() => go(following)}>
          {t.next}{steps[following].title} <Icon name="arrow" /></button></div>}
      </aside></>}
    </div>
  </main></DraftContext>
}
