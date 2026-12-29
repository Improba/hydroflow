'use strict'
const {chromium} = require(resolveModules() + '/playwright-core')
function resolveModules() {
 const {resolve} = require('node:path')
 return resolve(process.env.HYDROFLOW_FIELD_NODE_MODULES ?? '.work/field-view/node_modules')
}
const {pathToFileURL} = require('node:url')
const fs = require('node:fs')
const {resolve} = require('node:path')
const {createHash} = require('node:crypto')
const assert = require('node:assert/strict')
const root='docs/design/mockups'
const names=fs.readdirSync(root).filter(name=>name.endsWith('.html')).sort()
assert.equal(names.length,9)
const output=process.argv[2] ?? '.work/probe-review/layout'
fs.mkdirSync(output,{recursive:true})
const sha256=data=>createHash('sha256').update(data).digest('hex')
const save=(name,data)=>fs.writeFileSync(name,JSON.stringify(data,null,2)+'\n')
function measure(){
 const visible=e=>e.checkVisibility({checkOpacity:true,checkVisibilityCSS:true})
 const all=sel=>[...document.querySelectorAll(sel)].filter(visible)
 const targets=all('a,button,select').map(el=>{
  const {x,y,width,height}=el.getBoundingClientRect()
  return {tag:el.localName,textContent:el.textContent.trim(),href:el.getAttribute('href'),x,y,width,height}
 })
 const failures=[]
 for(const t of targets){
  if(t.width<44||t.height<44)failures.push('Target smaller than 44 CSS px '+t.textContent)
  if(t.x<0||t.y<0||t.x+t.width>innerWidth||t.y+t.height>innerHeight)failures.push('Outside viewport '+t.textContent)
  for(const s of targets){
   if(t!==s && t.x<s.x+s.width && s.x<t.x+t.width && t.y<s.y+s.height && s.y<t.y+t.height)
    failures.push('Overlapping targets '+t.textContent+' and '+s.textContent)
  }
 }
 const colors={}
 const luminance=color=>{
  const [r,g,b]=color.match(/[\d.]+/g).map(v=>v/255).map(v=>v<=0.04045?v/12.92:((v+0.055)/1.055)**2.4)
  return .2126*r+.7152*g+.0722*b
 }
 for(const el of all('body *')){
  if(el.localName==='option')continue
  if(el.clientWidth && el.scrollWidth>el.clientWidth+1)failures.push('Overflow '+el.localName)
  if(el.localName!=='select' && ![...el.childNodes].some(n=>n.nodeType===3&&n.textContent.trim()))continue
  let bg=el
  while(getComputedStyle(bg).backgroundColor==='rgba(0, 0, 0, 0)')bg=bg.parentElement
  const foreground=getComputedStyle(el).color, background=getComputedStyle(bg).backgroundColor
  const a=luminance(foreground), b=luminance(background)
  const ratio=(Math.max(a,b)+.05)/(Math.min(a,b)+.05)
  colors[foreground+' on '+background]=Math.floor(ratio*100)/100
  if(ratio<4.5)failures.push('Low text contrast '+el.localName)
 }
 const html=document.documentElement
 return {targets,colors,failures,dx:Math.max(0,html.scrollWidth-innerWidth),dy:Math.max(0,html.scrollHeight-innerHeight)}
}
async function run(){
 const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--disable-gpu']})
 try{
  const report={
   scope:'R-D3 English layout mockups only. Excludes field/, solver results and the production Studio.',
   browser:'Chromium '+browser.version(),offline:true,device_scale_factor:1,
   method:'Inspect rendered DOM in a fresh page per screen and viewport. Include the reference and six state options and the manual Relief view where present. Read CSS pixel target rectangles and document scroll extents. Check overlaps and clipped controls. Compute sRGB relative luminance contrast from computed text colour and nearest opaque ancestor background, including the element itself. Round down to two decimals. Excludes browser-native popups, hover and keyboard focus.',
   local_review_targets:'44 by 44 CSS pixels per visible link, button and select, text contrast at least 4.5:1 for all font sizes, no viewport overflow. These are review criteria, not an accessibility certification.',
   inputs_sha256:{},screens_1440x900_sha256:{},text_contrast:{},results:[],errors:[]
  }
  for(const file of [...names,'structure.css','structure.js','mask-demo.js','bridge.csv'])report.inputs_sha256[file]=sha256(fs.readFileSync(root+'/'+file))
  for(const [width,height] of [[1440,900],[1280,720],[1920,1080]]){
   const page=await browser.newPage({offline:true,viewport:{width,height},deviceScaleFactor:1})
   page.on('pageerror',err=>report.errors.push(err.message))
   page.on('requestfailed',req=>report.errors.push(req.url().split('/').pop()))
   for(const file of names){
    await page.goto(pathToFileURL(resolve(root,file)).href)
    await page.evaluate(()=>document.fonts.ready)
    const result={page:file,viewport:width+'x'+height,states:0,target_observations:0,min_width_px:width,min_height_px:height,min_contrast:Infinity,overflow_x_px:0,overflow_y_px:0}
    const record=async state=>{
     const {targets,colors,failures,dx,dy}=await page.evaluate(measure)
     if(dx||dy||failures.length)report.errors.push({file,width,state,dx,dy,failures})
     Object.assign(report.text_contrast,colors)
     result.states++
     result.target_observations+=targets.length
     result.min_width_px=Math.min(result.min_width_px,...targets.map(t=>t.width))
     result.min_height_px=Math.min(result.min_height_px,...targets.map(t=>t.height))
     result.min_contrast=Math.min(result.min_contrast,...Object.values(colors))
     result.overflow_x_px=Math.max(result.overflow_x_px,dx)
     result.overflow_y_px=Math.max(result.overflow_y_px,dy)
     if(width===1440 && state===0){
      const base=file.slice(0,-5)
      const png=await page.screenshot({path:output+'/'+base+'.png'})
      save(output+'/'+base+'.json',targets)
      report.screens_1440x900_sha256[base+'.png']=sha256(png)
     }
    }
    await record(0)
    if(await page.locator('[data-view=relief]').count()){
     await page.locator('[data-view=relief]').click()
     await record('relief')
     await page.locator('[data-view=plan]').click()
    }
    if(file==='compare.html'){
     const gate=page.locator('#mask-outcome')
     const picker=page.locator('#mask-case')
     const recorded=page.getByRole('heading',{name:'Recorded bridge peaks · P1'}).locator('..')
     const expected={
      missing:'A: unverified (exclusion mask unavailable). B: unverified (exclusion mask unavailable). Synthetic pair blocked from comparison.',
      inside:'A: outside the excluded square. B: excluded (inside the mask). Synthetic pair blocked from comparison.',
      edge:'A: outside the excluded square. B: excluded (on the mask edge). Synthetic pair blocked from comparison.',
      outside:'A: outside the excluded square. B: outside the excluded square. Synthetic pair passes the mask check. Other validity checks still apply.'
     }
     result.synthetic=Object.create(null)
     assert.equal(await picker.inputValue(),'missing')
     for(const projection of ['plan','relief']){
      await page.locator('[data-view='+projection+']').click()
      for(const fixture of ['missing','inside','edge','outside','missing']){
       await picker.selectOption(fixture)
       assert.equal(await gate.textContent(),expected[fixture])
       const peaks=await recorded.innerText()
       assert.match(peaks,/A · 8\.80 m.*Unverified: exclusion mask unavailable\./)
       assert.match(peaks,/B · 7\.07 m.*Unverified: exclusion mask unavailable\./)
       assert.match(peaks,/Bridge comparison blocked/)
       assert.doesNotMatch(await page.locator('main').innerText(),/1\.73/)
       await record(projection+'-'+fixture)
       result.synthetic[projection+'-'+fixture]=expected[fixture]
       if(width===1440){
        const name='compare-'+projection+'-'+fixture+'.png'
        const png=await page.screenshot({path:output+'/'+name})
        report.screens_1440x900_sha256[name]=sha256(png)
       }
      }
     }
    }
    for(let index=1;index<=6;index++){
     await page.selectOption('.bar select',{index})
     assert(await page.locator('aside').isVisible())
     await record(index)
    }
    report.results.push(result)
   }
   await page.close()
  }
  report.status=report.errors.length?'findings':'passed'
  console.log(report.status, report.errors, report.text_contrast, report.results.reduce((n,r)=>n+r.states,0))
  save(output+'/measurements.json',report)
  assert.deepEqual(report.errors,[])
 }finally{await browser.close()}
}
run().catch(error=>{console.error(error);process.exitCode=1})
