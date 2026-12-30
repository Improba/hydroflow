import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

export const directory = fileURLToPath(new URL('../', import.meta.url))
export const root = fileURLToPath(new URL('../../../', import.meta.url))

export const execute = promisify(execFile)

export async function loadCatalog() {
  const script = `
import json
import sys
import tomllib
from pathlib import Path

directory = Path(sys.argv[1])
def read(path):
    with path.open("rb") as stream:
        return tomllib.load(stream)

protocol = read(directory / "protocol.toml")
missions = {
    key: read(directory / "missions" / (key + ".toml"))
    for batch in protocol["execution"]["public_batches"]
    for key in batch
}
personas = {
    mission["persona"]: read(directory / "personas" / (mission["persona"] + ".toml"))
    for mission in missions.values()
}
print(json.dumps(dict(protocol=protocol, missions=missions, personas=personas)))
`
  const { stdout } = await execute('python3', ['-B', '-c', script, directory])
  return JSON.parse(stdout)
}

export async function planBatch(catalog, batch, path) {
  const { execution } = catalog.protocol
  const missionIds = execution.public_batches[batch - 1]
  if (!missionIds) throw new Error('Select one public batch with its number from --list')
  const testers = JSON.parse(await readFile(path, 'utf8'))
  if (!Array.isArray(testers) || testers.length !== execution.main_models + 1
      || testers.filter(t => t?.tier === 'main').length !== execution.main_models
      || testers.filter(t => t?.tier === 'small').length !== 1
      || testers.some(t => !['provider', 'model'].every(k => typeof t[k] === 'string' && t[k].trim()))
      || new Set(testers.map(t => JSON.stringify([t.provider, t.model]))).size !== testers.length) {
    throw new Error('Declare two distinct main models and one distinct small model with provider and name')
  }
  const cleanTesters = testers.map(({ tier, provider, model }) => ({ tier, provider, model }))
  const schedule = []
  for (const missionId of missionIds) {
    for (const tester of cleanTesters) {
      for (let repeat = 1; repeat <= execution.passes_per_model_per_mission; repeat++) {
        schedule.push({ mission_id: missionId, tester, repeat })
      }
    }
  }
  if (schedule.length > execution.max_passes_per_execution) throw new Error('Batch exceeds pass limit')
  return { batch, mission_ids: missionIds, testers: cleanTesters, schedule }
}

export function assignment(catalog, mission) {
  const { role, brief } = catalog.personas[mission.persona]
  return { role, brief, task: mission.task, questions: mission.questions.map(({ text }) => text) }
}

export async function scoring(...args) {
  const { stdout } = await execute('python3', ['-B', join(directory, 'runner', 'score_bridge.py'), ...args], {
    encoding: 'utf8',
    maxBuffer: 8 * 1024 * 1024,
  })
  return JSON.parse(stdout)
}

export async function publish(outputDirectory) {
  await execute('python3', ['-B', join(directory, 'scoring', 'report.py'), outputDirectory])
}
