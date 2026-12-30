import { chromium } from 'playwright'
import { spawn, execFileSync } from 'node:child_process'
import { once } from 'node:events'
import { createInterface } from 'node:readline'
import { mkdtempSync } from 'node:fs'
import { strict as assert } from 'node:assert'
import { createServer } from '../../front/node_modules/vite/dist/node/index.js'
const root=mkdtempSync('.work/browser/archive-')
const studies=['dummy','hydraulic'].map(name=>JSON.parse(execFileSync('target/ci/hydroflow',
 ['--root',root,'run','crates/hydroflow-model/examples/'+name+'.json'],{encoding:'utf8'})))
const srv=spawn('target/ci/hydroflow-server',['--root',root,'--port','0'],{stdio:['ignore','pipe','inherit']})
const closed=once(srv,'close')
const lines=createInterface({input:srv.stdout})
let vite,browser
try {
 process.env.HYDROFLOW_API_ORIGIN=(await once(lines,'line'))[0]
 vite=await createServer({root:'front',server:{port:48327}})
 await vite.listen()
 browser=await chromium.launch({channel:'chrome',headless:true})
 const page=await browser.newPage()
 const checks=[]
 for(const width of [1280,390]){
   await page.setViewportSize({width,height:790})
   await page.goto('http://127.0.0.1:48327/')
   await page.getByText('2 runs').waitFor({timeout:7500})
   const rows=page.locator('tbody tr')
   assert.equal(await rows.count(),2)
   for(let i=0;i<2;i++){
      const row=rows.filter({hasText:studies[i].run_id})
      assert.equal(await row.count(),1)
      assert.equal(await row.locator('.model-name').innerText(),
         ['Synthetic test','2D hydraulics (research)'][i])
      assert.equal(await row.locator('.digest').textContent(),studies[i].resolved_study_sha256)
   }
   const overflow=await page.evaluate(()=>document.documentElement.scrollWidth-window.innerWidth)
   assert.equal(overflow,0)
   checks.push({width,overflow,labels:await rows.locator('.model-name').allTextContents()})
 }
 console.log(JSON.stringify({version:browser.version(),checks}))
}finally{await browser?.close();await vite?.close();srv.kill();await closed}
