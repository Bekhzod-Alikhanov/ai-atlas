// Text that lies on other text or leaves the page, in all rooms of countries and regions, the story, the comparison and the table. Run by run.sh on /data; WIDTHS is replaced there.
(async()=>{const links=async(p,q)=>[...new DOMParser().parseFromString(await (await fetch(p)).text(),'text/html').querySelectorAll(q)].map(a=>a.getAttribute('href'));const slugs=[...new Set([...await links('/regions','.band a'),'/regions','/story/central-asia','/data','/compare','/weights','/weights?c=saint-vincent-and-the-grenadines&w=60-25-15','/compare?c=saint-vincent-and-the-grenadines,bosnia-and-herzegovina,united-arab-emirates,central-african-republic',...await links('/data','th a[href^="/country/"]')])];
const bad=[];let seen=0;const hit=(a,b)=>a.width&&b.width&&a.left<b.right-1&&b.left<a.right-1&&a.top<b.bottom-1&&b.top<a.bottom-1;
// The box of large letters is taller than the letters.
const slim=r=>({left:r.left,right:r.right,width:r.width,top:r.top+r.height*.2,bottom:r.bottom-r.height*.2});
const one=async(f,u)=>{await new Promise(r=>{f.onload=r;f.src=u});const d=f.contentDocument;if(f.width<700){const e=d.createElement('style');e.textContent='::-webkit-scrollbar{display:none}';d.head.append(e)}/* a phone has no scrollbar */await d.fonts.ready;if(/^.(compare|weights)[?]/.test(u))for(let i=0;i<60&&!d.documentElement.hasAttribute('data-ready');i++)await new Promise(r=>setTimeout(r,50));const w=d.documentElement;const say=(t)=>bad.push(f.width+' '+u.slice(9)+' '+t);
const range=e=>{const r=d.createRange();r.selectNodeContents(e);return r.getBoundingClientRect()};
if(w.scrollWidth>w.clientWidth)say('wide '+(w.scrollWidth-w.clientWidth));
const st=d.querySelector('.steps');if(st){const lab=[...st.querySelectorAll('b,span')].map(e=>[e.textContent,range(e)]);const box=[...st.closest('section').children].filter(e=>e!==st).map(e=>e.getBoundingClientRect());
for(const [t,r] of lab){if(box.some(b=>hit(r,b)))say('step on a neighbour: '+t);if(r.left<0||r.right>w.clientWidth)say('step off the page: '+t)}
for(let i=0;i<lab.length;i++)for(let j=i+1;j<lab.length;j++)if(hit(lab[i][1],lab[j][1]))say('steps: '+lab[i][0]+' / '+lab[j][0])}
for(const e of d.querySelectorAll('h1,h2,.doors a,.take a,.take button,#similar li')){const r=range(e);if(r.left<-1||r.right>w.clientWidth+1)say('off the page: '+e.textContent.slice(0,30))}
const v=[...d.querySelectorAll('#points li')].map(e=>[...e.querySelectorAll('b,strong,span')].map(x=>[x.textContent,range(x)]));for(let i=0;i+1<v.length;i++)for(const a of v[i])for(const b of v[i+1])if(hit(a[1],b[1]))say('vessels: '+a[0]+' / '+b[0]);
// A name, its number and its rank on one line of a chart.
for(const l of d.querySelectorAll('.lane,.band,.slot,.shares li,.standing li:not(.off),.ready button,.scale,.legend,.tones span')){const p=[...l.querySelectorAll('a,span,b,small,strong,p,button,input')].filter(e=>!e.children.length&&(e.textContent.trim()||e.value)).map(e=>[e.value||e.textContent,e.value?e.getBoundingClientRect():range(e)]);for(let i=0;i<p.length;i++){if(p[i][1].left<-1||p[i][1].right>w.clientWidth+1)say('off the page: '+p[i][0]);for(let j=i+1;j<p.length;j++)if(hit(slim(p[i][1]),slim(p[j][1])))say('lane: '+p[i][0]+' / '+p[j][0])}}
for(const x of d.querySelectorAll('.top a,.tools p,.tools select,.desk p,.first li,.legend *')){const r=range(x);if(r.width&&r.right>w.clientWidth+1)say('off the page: '+x.textContent.slice(0,20))}
seen++};
for(const wd of WIDTHS){await Promise.all(Array.from({length:4},async(_,k)=>{const f=document.createElement('iframe');f.width=wd;f.height=900;f.style.cssText='position:fixed;left:0;top:0;border:0';document.body.append(f);for(let i=k;i<slugs.length;i+=4)await one(f,slugs[i]);f.remove()}))}
return seen+" pages, BAD "+bad.length+" "+[...new Set(bad)].slice(0,40).join(' | ')})()
