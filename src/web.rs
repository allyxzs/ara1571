//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1571 — Environmental Complaint Builder</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#4ade8033,transparent),radial-gradient(800px 500px at 110% 110%,#2dd4bf2e,transparent),#0a0f16;color:#f4f7fb}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8eef7;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#4ade80,#2dd4bf);color:#0b1220}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#b9c6d8;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1fr;gap:18px;margin-top:22px}.kpis{grid-template-columns:repeat(auto-fit,minmax(160px,1fr))!important}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px}
.kpi b{font-size:30px;display:block;color:#4ade80}.kpi span{color:#aebdd2;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:12px 15px;border-radius:15px;background:rgba(255,255,255,.06);margin-top:9px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#4ade80}.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.14);margin-top:8px;overflow:hidden;width:100%}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#4ade80,#2dd4bf)}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0b1220;color:#f4f7fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#4ade80,#2dd4bf);color:#0b1220;cursor:pointer;margin-top:12px}
.note{color:#9fb0c7;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1571</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><svg viewBox="0 0 900 300" style="width:100%;height:auto" role="img"><path d="M0 210 C180 130,300 250,470 170 S760 70,900 130 L900 300 L0 300 Z" fill="#4ade80" opacity=".28"/><path d="M0 210 C180 130,300 250,470 170 S760 70,900 130" fill="none" stroke="#4ade80" stroke-width="10" stroke-linecap="round"/><path d="M0 245 C200 175,340 280,520 205 S780 115,900 165" fill="none" stroke="#2dd4bf" stroke-width="5" opacity=".8"/><g fill="#2dd4bf" stroke="#fff" stroke-width="3"><circle cx="150" cy="168" r="13"/><circle cx="360" cy="222" r="13"/><circle cx="560" cy="140" r="13"/><circle cx="760" cy="92" r="13"/></g></svg>
<p class="note"><span data-i18n="selected"></span>: <strong id="selname">–</strong></p>
<p class="note" data-i18n="herohint"></p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="total"></span><b id="k-total">–</b></div>
<div class="kpi"><span data-i18n="readiness"></span><b id="k-ready">–</b></div>
<div class="kpi"><span data-i18n="urgent"></span><b id="k-urgent">–</b></div>
<div class="kpi"><span data-i18n="avglevel"></span><b id="k-avg">–</b></div></div>
<h2 data-i18n="items"></h2><div id="rows"></div>
<h2 data-i18n="nextsteps"></h2><ul id="steps"></ul></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Environmental Complaint Builder", "subtitle": "A riverbank evidence map that turns environmental incidents into a structured, evidence-ready complaint — locally.", "hero": "Riverbank evidence map", "herohint": "Click a record to highlight it here.", "indicators": "Indicators", "total": "Records", "readiness": "Readiness %", "urgent": "Urgent open", "avglevel": "Avg level", "items": "Records by priority", "nextsteps": "Next steps checklist", "try": "Use your records", "tryhint": "Paste JSON like the example ({\"items\":[...]}) and analyze locally.", "run": "Analyze", "limits": "Honest legal limits: this is a local organizer and plain-language guide based only on data you provide. It is NOT legal advice and does not replace a lawyer, the public defender's office (Defensoria Pública), or official bodies. Laws, deadlines and procedures vary by place and change over time — always confirm with official sources and qualified professionals before acting.", "ok": "Updated.", "err": "Invalid JSON or records.", "level": "level", "evidence": "evidence/docs", "selected": "Selected", "kind_pollution": "Pollution", "kind_deforestation": "Deforestation", "kind_waste": "Waste", "kind_water": "Water", "kind_noise": "Noise", "status_answered": "Answered", "status_filed": "Filed", "status_draft": "Draft", "action_escalate": "Escalate urgently", "action_collect_evidence": "Collect evidence/documents", "action_follow_up": "Follow up on progress", "action_start": "Start this step", "action_keep_record": "Keep the record filed"}, "pt": {"title": "Construtor de Denúncia Ambiental", "subtitle": "Mapa de evidências na margem do rio que transforma incidentes ambientais em denúncia estruturada e pronta — localmente.", "hero": "Mapa de evidências da margem", "herohint": "Clique num registro para destacá-lo aqui.", "indicators": "Indicadores", "total": "Registros", "readiness": "Prontidão %", "urgent": "Urgentes abertos", "avglevel": "Nível médio", "items": "Registros por prioridade", "nextsteps": "Lista de próximos passos", "try": "Use seus registros", "tryhint": "Cole JSON como o exemplo ({\"items\":[...]}) e analise localmente.", "run": "Analisar", "limits": "Limites jurídicos honestos: este é um organizador local e guia em linguagem simples, baseado apenas nos dados que você fornece. NÃO é aconselhamento jurídico e não substitui advogado, Defensoria Pública nem órgãos oficiais. Leis, prazos e procedimentos variam por lugar e mudam com o tempo — confirme sempre em fontes oficiais e com profissionais qualificados antes de agir.", "ok": "Atualizado.", "err": "JSON ou registros inválidos.", "level": "nível", "evidence": "evidências/docs", "selected": "Selecionado", "kind_pollution": "Poluição", "kind_deforestation": "Desmatamento", "kind_waste": "Resíduos", "kind_water": "Água", "kind_noise": "Ruído", "status_answered": "Respondido", "status_filed": "Protocolado", "status_draft": "Rascunho", "action_escalate": "Escalar com urgência", "action_collect_evidence": "Coletar evidências/documentos", "action_follow_up": "Acompanhar o andamento", "action_start": "Iniciar esta etapa", "action_keep_record": "Manter o registro arquivado"}, "es": {"title": "Constructor de Denuncia Ambiental", "subtitle": "Mapa de evidencias en la orilla del río que convierte incidentes ambientales en una denuncia estructurada y lista — localmente.", "hero": "Mapa de evidencias de la orilla", "herohint": "Haz clic en un registro para resaltarlo aquí.", "indicators": "Indicadores", "total": "Registros", "readiness": "Preparación %", "urgent": "Urgentes abiertos", "avglevel": "Nivel medio", "items": "Registros por prioridad", "nextsteps": "Lista de próximos pasos", "try": "Usa tus registros", "tryhint": "Pega JSON como el ejemplo ({\"items\":[...]}) y analiza localmente.", "run": "Analizar", "limits": "Límites jurídicos honestos: este es un organizador local y guía en lenguaje sencillo, basado solo en los datos que aportas. NO es asesoramiento jurídico y no sustituye a un abogado, la defensoría pública ni organismos oficiales. Las leyes, plazos y procedimientos varían según el lugar y cambian con el tiempo: confirma siempre en fuentes oficiales y con profesionales cualificados antes de actuar.", "ok": "Actualizado.", "err": "JSON o registros no válidos.", "level": "nivel", "evidence": "evidencias/docs", "selected": "Seleccionado", "kind_pollution": "Contaminación", "kind_deforestation": "Deforestación", "kind_waste": "Residuos", "kind_water": "Agua", "kind_noise": "Ruido", "status_answered": "Respondido", "status_filed": "Presentado", "status_draft": "Borrador", "action_escalate": "Escalar con urgencia", "action_collect_evidence": "Reunir evidencias/documentos", "action_follow_up": "Hacer seguimiento", "action_start": "Iniciar esta etapa", "action_keep_record": "Mantener el registro archivado"}};
let lang=localStorage.getItem("ara1571-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data,t=I18N[lang];
 document.getElementById("k-total").textContent=d.count;
 document.getElementById("k-ready").textContent=d.readiness_pct+"%";
 document.getElementById("k-urgent").textContent=d.urgent_count;
 document.getElementById("k-avg").textContent=d.avg_level;
 document.getElementById("selname").textContent=d.items[sel]?d.items[sel].name:"–";
 document.getElementById("rows").innerHTML=d.items.map((p,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+p.name+'</strong><span>'+t["kind_"+p.kind]+' · '+t.level+' '+p.level+'/5 · '+t["status_"+p.status]+' · '+p.evidence+' '+t.evidence+'</span><div class="bar"><i style="width:'+(p.level*20)+'%"></i></div></div>').join("");
 document.getElementById("steps").innerHTML=d.next_steps.map(s=>"<li><strong>"+s.name+"</strong> — "+t["action_"+s.action]+"</li>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1571-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/build",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"items": [{"name": "Oil sheen below the bridge", "kind": "pollution", "level": 5, "status": "draft", "evidence": 4}, {"name": "Clearing on the north bank", "kind": "deforestation", "level": 5, "status": "filed", "evidence": 6}]},null,2);
apply();
</script></body></html>
"##;
