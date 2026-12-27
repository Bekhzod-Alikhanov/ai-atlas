// The first page: labels of its five halls on other labels, on the ruler or off the page. Run by run.sh on /data; WIDTHS is replaced there.
(async()=>{const bad=[];let seen=0;const sl=ms=>new Promise(r=>setTimeout(r,ms));
const hit=(a,b)=>a.left<b.right-1&&b.left<a.right-1&&a.top<b.bottom-1&&b.top<a.bottom-1;
const deep=(a,b)=>' ('+Math.round(Math.min(a.bottom-b.top,b.bottom-a.top))+'px)';
const slim=r=>({left:r.left,right:r.right,top:r.top+(r.bottom-r.top)*.2,bottom:r.bottom-(r.bottom-r.top)*.2});
for(const [w,h] of WIDTHS){const f=document.createElement('iframe');f.width=w;f.height=h;f.style.cssText='position:fixed;left:0;top:0;border:0';document.body.append(f);
for(const c of ['','?c=uzbekistan','?c=eritrea','?c=spain','?c=liechtenstein','?c=bosnia-and-herzegovina','?c=saint-vincent-and-the-grenadines']){await new Promise(r=>{f.onload=r;f.src='/'+c});const d=f.contentDocument,W=f.contentWindow;if(w<700){const e=d.createElement('style');e.textContent='::-webkit-scrollbar{display:none}';d.head.append(e)}/* a phone has no scrollbar */await d.fonts.ready;for(let i=0;i<80&&!d.documentElement.hasAttribute('data-ready');i++)await sl(50);d.documentElement.style.scrollBehavior='auto';
const range=e=>{const r=d.createRange();r.selectNodeContents(e);const q=r.getBoundingClientRect();return {left:q.left,right:q.right,top:q.top,bottom:q.bottom,width:q.width}};
const shown=e=>{let o=1;for(let x=e;x;x=x.parentElement){const s=W.getComputedStyle(x);if(s.display==='none'||s.visibility==='hidden')return false;o*=+s.opacity}return o>.3};
for(let k=1;k<=5;k++){d.querySelectorAll('.hall')[k-1].scrollIntoView();await sl(140);seen++;const say=t=>bad.push(w+'x'+h+' hall '+k+' '+c+' '+t);
const texts=[...d.querySelectorAll('.s'+k+' *, .tag strong, .tag span')].filter(e=>[...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim())&&shown(e)).map(e=>[e.textContent.trim().slice(0,24),range(e),e]).filter(t=>t[1].width>1);
const hall=d.querySelectorAll('.hall')[k-1],own=[...hall.querySelectorAll('h1,h2,.lead,.plaque,.find label,.find input,.find a')].filter(shown).map(e=>[e.className||e.tagName,e.matches('.plaque,input')?e.getBoundingClientRect():slim(range(e)),e]);
for(let i=0;i<texts.length;i++){const [t,r]=texts[i];if(r.left<-1||r.right>d.documentElement.clientWidth+1)say('off the page: '+t);for(let j=i+1;j<texts.length;j++)if(!(texts[i][2].closest('.tag')&&texts[j][2].closest('.tag'))&&!texts[i][2].contains(texts[j][2])&&!texts[j][2].contains(texts[i][2])&&hit(slim(r),slim(texts[j][1])))say(t+' / '+texts[j][0]+deep(slim(r),slim(texts[j][1])));for(const [n,q] of own)if(hit(slim(r),q))say(t+' / '+n+deep(slim(r),q))}
const line=d.querySelector('.s'+k+' .ruler');if(line&&shown(line)){const y=line.getBoundingClientRect().top;for(const m of d.querySelectorAll('.s'+k+' .mark'))if(shown(m)){const r=range(m);if(r.top<y&&r.bottom>y)say('on the ruler: '+m.textContent.trim())}}}}
f.remove()}
return seen+" views of the halls, BAD "+bad.length+" "+[...new Set(bad)].slice(0,30).join(' | ')})()
