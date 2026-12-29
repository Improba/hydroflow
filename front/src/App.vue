<script setup lang="ts">
import { onMounted, shallowRef } from 'vue'
import { listRuns, stateLabels } from './runs.ts'

type Page =
  | { kind: 'loading' }
  | { kind: 'ready'; runs: Awaited<ReturnType<typeof listRuns>> }
  | { kind: 'error'; message: string }

const page = shallowRef<Page>({ kind: 'loading' })

const utc = new Intl.DateTimeFormat('en-GB', {
  dateStyle: 'medium',
  timeStyle: 'medium',
  timeZone: 'UTC',
})

async function refresh() {
  page.value = { kind: 'loading' }
  try {
    page.value = { kind: 'ready', runs: await listRuns() }
  } catch (error) {
    const message = error instanceof Error ? error.message : 'Try again.'
    page.value = { kind: 'error', message }
  }
}

onMounted(refresh)
</script>

<template>
  <header class="masthead">
    <div class="frame masthead-content">
      <div class="wordmark">
        <span class="brand-mark" aria-hidden="true"><i></i><i></i><i></i></span>
        HydroFlow
      </div>
      <span class="masthead-label">Local archive</span>
    </div>
  </header>

  <main class="frame workspace">
    <div class="page-heading">
      <div>
        <h1>Synthetic runs</h1>
        <p>Run records from the local synthetic engine.</p>
      </div>
      <button
        type="button"
        :disabled="page.kind === 'loading'"
        @click="refresh"
      >
        <span aria-hidden="true">↻</span>
        {{ page.kind === 'error' ? 'Retry' : 'Refresh' }}
      </button>
    </div>

    <section class="archive" aria-labelledby="archive-heading">
      <div class="archive-heading">
        <h2 id="archive-heading">Run history</h2>
        <span v-if="page.kind === 'ready'" class="count" role="status">
          {{ page.runs.length }} {{ page.runs.length === 1 ? 'run' : 'runs' }}
        </span>
      </div>

      <div v-if="page.kind === 'loading'" class="message" role="status">
        <span class="spinner" aria-hidden="true"></span>
        <p>Loading run history…</p>
      </div>

      <div v-else-if="page.kind === 'error'" class="message message-error" role="alert">
        <span class="state-icon" aria-hidden="true">!</span>
        <p><strong>Could not load runs</strong></p>
        <p>{{ page.message }}</p>
      </div>

      <div v-else-if="page.runs.length === 0" class="message">
        <span class="state-icon empty-icon" aria-hidden="true"></span>
        <p><strong>No runs yet</strong></p>
        <p>Start a synthetic run through the local API, then refresh this list.</p>
      </div>

      <div v-else class="table-wrap" tabindex="0" role="region" aria-label="Run table">
        <table aria-labelledby="archive-heading">
          <thead>
            <tr>
              <th scope="col">Run ID</th>
              <th scope="col">State</th>
              <th scope="col">Queued at <span class="utc">(UTC)</span></th>
              <th scope="col">Study SHA-256</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="run in page.runs" :key="run.run_id">
              <th scope="row"><code class="run-id">{{ run.run_id }}</code></th>
              <td>
                <span class="mobile-label" aria-hidden="true">State</span>
                <span class="run-state" :data-state="run.state">{{ stateLabels[run.state] }}</span>
              </td>
              <td>
                <span class="mobile-label" aria-hidden="true">Queued (UTC)</span>
                <time :datetime="run.queued_at">{{ utc.format(new Date(run.queued_at)) }}</time>
              </td>
              <td><span class="mobile-label" aria-hidden="true">Study SHA-256</span><code class="digest" :title="run.resolved_study_sha256">{{ run.resolved_study_sha256 }}</code></td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </main>
</template>
