use crate::i18n::LANG;
use crate::pages::{
    central_asia::CentralAsia,
    compare::Compare,
    country::{Country, slugs},
    data::Data,
    lost::Lost,
    region::{self, Region, Regions},
    weights::Weights,
    world::World,
};
use leptos::prelude::*;
use leptos_meta::{MetaTags, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::static_routes::{StaticParamsMap, StaticRoute};
use leptos_router::{SsrMode, path};

/// Runs before everything else: if a file of the page fails, the page says so instead of staying mute.
const WATCH: &str = "(()=>{const d=document.documentElement;if(/[?&](c|w|r)\\b/.test(location.search))d.setAttribute('data-linked','');const f=()=>{if(!d.hasAttribute('data-ready'))d.setAttribute('data-failed','')};addEventListener('unhandledrejection',f);addEventListener('error',f,true)})()";

/// Links to the first version of the site had everything on one page. They lead to the pages that answer the same now.
const MOVED: &str = "(()=>{const l=location,q=new URLSearchParams(l.search);if(l.pathname!=='/'&&l.pathname!=='/weights')return;const word=n=>(q.get(n)||'').replace(/[^a-z-]/g,''),c=word('c'),who=c||'united-states',m=q.get('m');let to='';if(q.has('story')||m==='story'){const s=+q.get('s');to='/story/central-asia'+(s>=1&&s<=8?'#step-'+s:'')}else if(m==='reforms'){to='/country/'+who+(/^[\\d:.,]+$/.test(q.get('r')||'')?'?r='+q.get('r'):'')+'#what-if'}else if(m==='goal'){to=word('g')?'/compare?c='+who+','+word('g'):'/country/'+who+'#similar'}else if(q.get('v')==='leaders'||(l.pathname==='/'&&(q.has('w')||q.has('v')||q.has('flat')))){const k=[c&&'c='+c,/^[\\d.-]+$/.test(q.get('w')||'')&&'w='+q.get('w')].filter(Boolean).join('&');to='/weights'+(k?'?'+k:'')+(q.get('v')==='leaders'?'#first':'')}if(to)l.replace(to)})()";

/// The browser may fetch a page of ours while the mouse rests on its link or a finger touches it, so it opens at once.
/// Browsers that do not know the rule pass it by. The table for download is not a page.
const AHEAD: &str = r#"{"prefetch":[{"where":{"and":[{"href_matches":"/*"},{"not":{"href_matches":"/*.csv"}}]},"eagerness":"moderate"}]}"#;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang=LANG>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="robots" content="noindex"/>
                <link rel="icon" href="/icon.svg" type="image/svg+xml"/>
                <script inner_html=MOVED></script>
                <script inner_html=WATCH></script>
                <script type="speculationrules" inner_html=AHEAD></script>
                <HydrationScripts options islands=true/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Router>
            <Routes fallback=Lost>
                <Route path=path!("/") view=World ssr=SsrMode::Static(StaticRoute::new())/>
                <Route
                    path=path!("/country/:slug")
                    view=Country
                    ssr=SsrMode::Static(
                        StaticRoute::new()
                            .prerender_params(|| async {
                                let mut all = StaticParamsMap::new();
                                all.insert("slug", slugs());
                                all
                            }),
                    )
                />
                <Route path=path!("/regions") view=Regions ssr=SsrMode::Static(StaticRoute::new())/>
                <Route
                    path=path!("/region/:slug")
                    view=Region
                    ssr=SsrMode::Static(
                        StaticRoute::new()
                            .prerender_params(|| async {
                                let mut all = StaticParamsMap::new();
                                all.insert("slug", region::slugs());
                                all
                            }),
                    )
                />
                <Route path=path!("/story/central-asia") view=CentralAsia ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/compare") view=Compare ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/404") view=Lost ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/data") view=Data ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/weights") view=Weights ssr=SsrMode::Static(StaticRoute::new())/>
            </Routes>
        </Router>
    }
}
