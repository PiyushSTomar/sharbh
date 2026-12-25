//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/learn/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `srx_island.wasm`,
/// evaluates Sharbh Cedar and Org Lock invariants strictly on user events,
/// syncs 3-tab hash anchors, and leaves build-time static output visible on failure.
pub const STUDIO_BOOT_JS: &str = r##"const $=i=>document.getElementById(i),s=document.querySelector('script[data-island="studio"]');
const T=["org-mdm","optical","grammar"],tr=T.map((_,i)=>$("studio-tab-"+(i+1)));
const syncTab=h=>{const i=T.indexOf((h||"").replace(/^#/,""));if(i>=0&&tr[i])tr[i].checked=1;};
tr.forEach((r,i)=>{if(r)r.addEventListener("change",()=>{if(r.checked)history.replaceState(null,"","#"+T[i]);});});
const rawHash=location.hash.slice(1);if(T.includes(rawHash))syncTab(rawHash);
const st=$("studio-status"),out=$("studio-out"),pr=$("srx-preset"),pn=$("srx-principal"),ac=$("srx-action"),au=$("srx-autonomy"),ti=$("srx-tier"),eg=$("srx-egress"),cp=$("studio-copy"),rs=$("studio-reset");
const oa=$("srx-org-autonomy"),ot=$("srx-org-tier"),oe=$("srx-org-egress"),og=$("srx-org-active");
const cf=["srx-tainted","srx-protected","srx-voice","srx-approved","srx-biometric","srx-pinned","srx-declass"].map($);
const of=["srx-org-active","srx-repo-llm","srx-repo-hooks","srx-org-freeze","srx-plan-ro"].map($);
const say=(m,k)=>{if(st){st.textContent=m;if(k)st.dataset.state=k;}};
const node=(id,sub,k)=>{const g=$(id),t=$(id+"-sub");if(g&&k)g.dataset.state=k;if(t)t.textContent=sub;};
const lbl=e=>e?.options[e.selectedIndex]?.text||"";
if(!s||!out||!pr||!pn||!ac||!au||!ti||!eg||cf.some(x=>!x))say("Controls unavailable; showing static receipt.","warn");
else{
const wu=s.dataset.wasmUrl||"",wi=s.dataset.wasmIntegrity||"";
if(!wu||!wi)say("Integrity metadata unavailable; showing static receipt.","warn");
else(async()=>{try{
const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
if(!res.ok)throw new Error("HTTP "+res.status);
const {instance}=await WebAssembly.instantiate(await res.arrayBuffer(),{});
const ex=instance.exports;if(!ex.studio_init())throw new Error("init failed");
const td=new TextDecoder();
const bits=list=>list.reduce((v,c,i)=>v|(c&&c.checked?1<<i:0),0);
const setBits=(list,v)=>list.forEach((c,i)=>{if(c)c.checked=!!(v&(1<<i));});
const run=sync=>{
const p=+pn.value||0,a=+ac.value||0,u=+au.value||0,t=+ti.value||0,e=+eg.value||0,f=bits(cf);
const ca=oa?+oa.value||0:3,ct=ot?+ot.value||0:2,ce=oe?+oe.value||0:2,fv=bits(of);
const rc=ex.studio_eval_org?ex.studio_eval_org(p,a,u,t,e,f,ca,ct,ce,fv):ex.studio_eval(p,a,u,t,e,f),m=ex.memory.buffer;
const txt=td.decode(new Uint8Array(m,ex.studio_out_ptr(),ex.studio_out_len()));
const msg=td.decode(new Uint8Array(m,ex.studio_status_ptr(),ex.studio_status_len()));
out.textContent=txt;
const tone=rc===1?"ok":rc===3?"warn":"danger",dec=rc===1?"ALLOW":rc===3?"ASK":"DENY";
let rule="0 forbid rules";try{const j=JSON.parse(txt);rule=j.forbid_rules?.[0]||j.advice?.[0]||rule;}catch{}
say(msg,tone);
node("srx-f1",(lbl(pn)+" / "+lbl(ac)).slice(0,26),"info");
node("srx-f2",(lbl(au)+" / "+lbl(ti)).slice(0,26),og&&og.checked?"info":u===3&&t===2?"danger":"warn");
node("srx-f3",rule.slice(0,26),tone);
node("srx-f4",dec,tone);
if(sync)history.replaceState(null,"","#p="+p+"&a="+a+"&au="+u+"&t="+t+"&e="+e+"&f="+f+"&oa="+ca+"&ot="+ct+"&oe="+ce+"&of="+fv);
};
const apply=(i,sync)=>{
const opt=pr.options[i],dv=opt?.dataset?.v;if(!dv)return;
const v=dv.split(",").map(x=>+x||0);
pn.value=String(v[0]);ac.value=String(v[1]);au.value=String(v[2]);ti.value=String(v[3]);eg.value=String(v[4]);setBits(cf,v[5]);
if(oa)oa.value=String(v[6]);if(ot)ot.value=String(v[7]);if(oe)oe.value=String(v[8]);setBits(of,v[9]);run(sync);
};
pr.addEventListener("change",()=>apply(+pr.value||0,1));
for(const el of [pn,ac,au,ti,eg,oa,ot,oe,...cf,...of])if(el)el.addEventListener("change",()=>run(1));
if(cp)cp.addEventListener("click",()=>{
run(1);const ok=navigator.clipboard?.writeText;
if(!ok){say("Copy URL from address bar.","warn");return;}
navigator.clipboard.writeText(location.href).then(()=>{cp.textContent="Copied";say("Permalink copied.","info");setTimeout(()=>cp.textContent="Copy Permalink",1500);}).catch(()=>say("Copy URL from address bar.","warn"));
});
if(rs)rs.addEventListener("click",()=>{history.replaceState(null,"",location.pathname+location.search+"#org-mdm");syncTab("org-mdm");pr.value="0";apply(0,0);});
const hp=new URLSearchParams(rawHash);
if(hp.has("preset")){const i=+hp.get("preset")||0;pr.value=String(i);apply(i,0);}
else if(hp.has("p")){pn.value=hp.get("p")||"0";ac.value=hp.get("a")||"0";au.value=hp.get("au")||"0";ti.value=hp.get("t")||"1";eg.value=hp.get("e")||"1";setBits(cf,+hp.get("f")||0);if(oa&&hp.has("oa"))oa.value=hp.get("oa");if(ot&&hp.has("ot"))ot.value=hp.get("ot");if(oe&&hp.has("oe"))oe.value=hp.get("oe");if(hp.has("of"))setBits(of,+hp.get("of")||0);run(0);}
else apply(0,0);
}catch(e){say("WASM studio failed ("+(e?.message||"error")+"); showing static receipt.","warn");}})();
}
"##;
