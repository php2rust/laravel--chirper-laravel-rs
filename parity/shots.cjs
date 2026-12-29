const {chromium}=require('playwright'),fs=require('fs'),c=require('crypto');const root=process.env.PARITY_ROOT||'..';const cdn=root+'/cdn/package/';const out=root+'/shots';fs.mkdirSync(out,{recursive:true});
async function run(name,base){const b=await chromium.launch();const errors=[];const shots={};
 for(const [vp,width] of [['desktop',1280],['phone',390]]){const x=await b.newContext({viewport:{width,height:900},reducedMotion:'no-preference'});
 await x.route('**/*',r=>{const u=r.request().url();if(u.startsWith(base))return r.continue();
  if(u.endsWith('daisyui@5'))return r.fulfill({path:cdn+'daisyui.css',contentType:'text/css'});if(u.includes('themes.css'))return r.fulfill({path:cdn+'themes.css',contentType:'text/css'});
  if(u.includes('avatars'))return r.fulfill({contentType:'image/svg+xml',body:'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><rect width="9" height="9" fill="#48c"/></svg>'});return r.abort()});
 const p=await x.newPage();p.on('pageerror',e=>errors.push(String(e)));p.on('dialog',d=>d.accept());
 const shot=async n=>{await p.waitForLoadState('load');await p.waitForTimeout(400);await p.evaluate(()=>Promise.all(document.getAnimations().filter(a=>a instanceof CSSTransition).map(a=>a.finished)));const f=`${out}/${name}-${vp}-${n}.png`;const buf=await p.screenshot({path:f,fullPage:true,animations:'disabled',style:'.toast{display:none!important} *{caret-color:transparent!important}'});shots[vp+' '+n]=c.createHash('sha256').update(buf).digest('hex')};
 const toast=async()=>(await p.locator('.toast span').textContent()).trim();const log=[];
 await p.goto(base+'/');await shot('feed');await p.goto(base+'/register');await shot('register');
 await p.fill('[name=name]','Demo');await p.fill('[name=email]','not-mail@x');await p.fill('[name=password]','short');await p.fill('[name=password_confirmation]','other');await p.click('form button');await p.waitForLoadState();await shot('register-errors');
 await p.goto(base+'/login');await shot('login');await p.fill('[name=email]','bob@example.com');await p.fill('[name=password]','wrong');await p.click('form button');await p.waitForLoadState();await shot('login-error');
 await p.fill('[name=email]','bob@example.com');await p.fill('[name=password]','password1');await p.click('form button');await p.waitForURL(base+'/');log.push(await toast());await shot('signed-in');
 await p.click('a:text("Edit")');await p.waitForURL('**/edit');await shot('edit');await p.click('text=Cancel');
 await p.fill('textarea','Browser chirp');await p.click('button:text-is("Chirp")');await p.waitForURL(base+'/');log.push(await toast(),await p.locator('text=Browser chirp').count());
 await p.locator('button:text-is("Delete")').first().click();await p.waitForLoadState();log.push(await toast(),await p.locator('text=Browser chirp').count());
 await p.click('text=Logout');await p.waitForLoadState();log.push(await toast());shots[vp+' flow']=JSON.stringify(log);await x.close()}
 await b.close();return{shots,errors}}
(async()=>{const [a,b]=await Promise.all([run('php','http://localhost:8001'),run('rust','http://localhost:8002')]);for(const k in a.shots)console.log(a.shots[k]===b.shots[k]?'SAME':'DIFF',k,k.endsWith('flow')?a.shots[k]+(a.shots[k]===b.shots[k]?'':b.shots[k]):'');console.log(a.errors,b.errors)})()
