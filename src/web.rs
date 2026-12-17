//! Trilingual page for ARA 1071 (EN default, PT, ES): interactive route comparator.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1071 — Road Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#5c3a05,transparent),radial-gradient(800px 500px at 110% 110%,#3a2403,transparent),#120d06;color:#fff6e5}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffe3b3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ffb340,#ff8a3d);color:#3a2403}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#e8cf9f;max-width:760px;line-height:1.55}
.road{height:10px;border-radius:99px;background:#241a0c;margin:16px 0 4px;position:relative;overflow:hidden}
.road i{position:absolute;inset:3px 0;background:repeating-linear-gradient(90deg,#ffb340 0 44px,transparent 44px 76px);opacity:.75}
.grid{display:grid;grid-template-columns:minmax(300px,420px) 1fr;gap:18px;align-items:start}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
fieldset{border:1px solid rgba(255,179,64,.35);border-radius:18px;padding:14px;margin:12px 0}
legend{padding:0 8px;color:#ffb340;font-weight:800}
.frow{display:grid;grid-template-columns:repeat(auto-fit,minmax(120px,1fr));gap:10px}
label{font-size:13px;color:#e8cf9f;display:block}
input{width:100%;margin-top:4px;border-radius:12px;border:1px solid rgba(255,255,255,.22);background:#1a1206;color:#fff6e5;padding:10px;font-size:15px}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#ffb340,#ff8a3d);color:#3a2403;cursor:pointer;margin-top:12px}
.btn.ghost{background:rgba(255,255,255,.1);color:#ffe3b3;border:1px solid rgba(255,179,64,.5)}
.btn.small{padding:7px 14px;margin-top:8px}
.route{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:2px solid rgba(255,255,255,.14);margin-top:14px}
.route.win{border-color:#ffb340;box-shadow:0 0 26px rgba(255,179,64,.28)}
.route h3{margin:0;font-size:21px;display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between}
.big{font-size:46px;font-weight:900;color:#ffb340;line-height:1}
.badge{background:linear-gradient(90deg,#ffb340,#ff8a3d);color:#3a2403;border-radius:999px;padding:4px 12px;font-size:12px;font-weight:900}
.tag{border:1px solid rgba(255,179,64,.6);color:#ffcf87;border-radius:999px;padding:3px 10px;font-size:12px;font-weight:700}
.tags{display:flex;flex-wrap:wrap;gap:7px;margin-top:10px}
.bar{height:13px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#ffb340,#ff8a3d)}
.mini{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:10px;margin-top:12px;font-size:13px;color:#e8cf9f}
.mini b{display:block;font-size:19px;color:#fff6e5}
.mini .bar{height:8px;margin-top:5px}
.warn{color:#ffb59d;font-size:13px;margin-top:10px;line-height:1.5}
.note{color:#d9b77c;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1071</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="road"><i></i></div>
<div class="grid">
<section class="card"><h2 data-i18n="formtitle"></h2><p class="note" data-i18n="formhint"></p>
<div class="frow">
<label><span data-i18n="fuelprice"></span><input id="fuel_price" type="number" step="0.01" min="0"></label>
<label><span data-i18n="consumption"></span><input id="consumption" type="number" step="0.1" min="0.1"></label>
</div>
<div id="routes"></div>
<button class="btn ghost" id="add" data-i18n="addroute"></button>
<button class="btn" id="run" data-i18n="compare"></button>
<p id="msg" class="note"></p></section>
<section class="card"><h2 data-i18n="comparator"></h2><div id="results"></div>
<h3 data-i18n="caveats"></h3><ul id="caveatlist"></ul></section>
</div>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Road Guide",subtitle:"Compare the routes you are considering — distance, tolls, pavement, stops and time — with total cost (tolls + fuel) and an explainable score. Private and offline.",formtitle:"Your routes",formhint:"Edit the values, add or remove routes, then compare. Score: cost 40 + time 30 + pavement 20 + fewest stops 10.",fuelprice:"Fuel price / litre",consumption:"Consumption (km/litre)",addroute:"Add route",compare:"Compare routes",comparator:"Route comparator",recommended:"Recommended",cheapest:"Cheapest",fastest:"Fastest",bestpavement:"Best pavement",score:"score",totalcost:"Total cost",fuelcost:"Fuel cost",toll:"Tolls",distance:"Distance (km)",pavement:"Pavement 0–10",stops:"Planned stops",minutes:"Time (min)",route:"Route",remove:"Remove",costpts:"Cost /40",timepts:"Time /30",pavpts:"Pavement /20",stoppts:"Stops /10",perkm:"per km",avgspeed:"Avg km/h",litres:"Fuel (litres)",warnings:"Watch out",nowarnings:"No warnings for this route.",caveats:"Before you drive",limits:"Honest limits: a local comparison of the numbers you type in. It does not replace official traffic, toll or road-condition information, and it has no live data — check official sources before travelling.",ok:"Comparison updated.",err:"Check the values: distance and time above zero, pavement 0–10, stops a whole number.",rough_pavement:"Rough pavement — expect slower, less comfortable driving.",no_rest_stop:"Long drive with no planned rest stop.",long_drive_rest:"Very long drive — plan rest breaks and consider splitting the trip.",check_speed_limits:"Implied average speed is high — check speed limits and your time estimate.",check_official:"Check official traffic and road-condition information before leaving.",tolls_change:"Toll and fuel prices change — confirm current values.",weather_and_works:"Weather and roadworks can change time and safety on any route."},
pt:{title:"Guia de Estradas",subtitle:"Compare as rotas que você está considerando — distância, pedágios, pavimento, paradas e tempo — com custo total (pedágio + combustível) e pontuação explicável. Privado e offline.",formtitle:"Suas rotas",formhint:"Edite os valores, adicione ou remova rotas e compare. Pontuação: custo 40 + tempo 30 + pavimento 20 + menos paradas 10.",fuelprice:"Preço do combustível / litro",consumption:"Consumo (km/litro)",addroute:"Adicionar rota",compare:"Comparar rotas",comparator:"Comparador de rotas",recommended:"Recomendada",cheapest:"Mais barata",fastest:"Mais rápida",bestpavement:"Melhor pavimento",score:"pontos",totalcost:"Custo total",fuelcost:"Custo de combustível",toll:"Pedágios",distance:"Distância (km)",pavement:"Pavimento 0–10",stops:"Paradas planejadas",minutes:"Tempo (min)",route:"Rota",remove:"Remover",costpts:"Custo /40",timepts:"Tempo /30",pavpts:"Pavimento /20",stoppts:"Paradas /10",perkm:"por km",avgspeed:"Média km/h",litres:"Combustível (litros)",warnings:"Atenção",nowarnings:"Sem avisos para esta rota.",caveats:"Antes de pegar a estrada",limits:"Limites honestos: comparação local dos números que você digita. Não substitui informações oficiais de trânsito, pedágio ou condições da rodovia, e não tem dados ao vivo — confira fontes oficiais antes de viajar.",ok:"Comparação atualizada.",err:"Confira os valores: distância e tempo acima de zero, pavimento 0–10, paradas em número inteiro.",rough_pavement:"Pavimento ruim — espere viagem mais lenta e menos confortável.",no_rest_stop:"Viagem longa sem parada de descanso planejada.",long_drive_rest:"Viagem muito longa — planeje descansos e considere dividir o trajeto.",check_speed_limits:"A velocidade média implícita é alta — confira limites e sua estimativa de tempo.",check_official:"Confira informações oficiais de trânsito e condições da rodovia antes de sair.",tolls_change:"Pedágios e combustível mudam de preço — confirme os valores atuais.",weather_and_works:"Clima e obras podem mudar tempo e segurança em qualquer rota."},
es:{title:"Guía de Carreteras",subtitle:"Compara las rutas que estás considerando — distancia, peajes, pavimento, paradas y tiempo — con costo total (peaje + combustible) y una puntuación explicable. Privado y sin conexión.",formtitle:"Tus rutas",formhint:"Edita los valores, añade o quita rutas y compara. Puntuación: costo 40 + tiempo 30 + pavimento 20 + menos paradas 10.",fuelprice:"Precio del combustible / litro",consumption:"Consumo (km/litro)",addroute:"Añadir ruta",compare:"Comparar rutas",comparator:"Comparador de rutas",recommended:"Recomendada",cheapest:"Más barata",fastest:"Más rápida",bestpavement:"Mejor pavimento",score:"puntos",totalcost:"Costo total",fuelcost:"Costo de combustible",toll:"Peajes",distance:"Distancia (km)",pavement:"Pavimento 0–10",stops:"Paradas planificadas",minutes:"Tiempo (min)",route:"Ruta",remove:"Quitar",costpts:"Costo /40",timepts:"Tiempo /30",pavpts:"Pavimento /20",stoppts:"Paradas /10",perkm:"por km",avgspeed:"Media km/h",litres:"Combustible (litros)",warnings:"Atención",nowarnings:"Sin avisos para esta ruta.",caveats:"Antes de conducir",limits:"Límites honestos: comparación local de los números que escribes. No sustituye la información oficial de tráfico, peajes o estado de la carretera, y no tiene datos en vivo: consulta fuentes oficiales antes de viajar.",ok:"Comparación actualizada.",err:"Revisa los valores: distancia y tiempo mayores que cero, pavimento 0–10, paradas en número entero.",rough_pavement:"Pavimento malo: espera un viaje más lento y menos cómodo.",no_rest_stop:"Viaje largo sin parada de descanso planificada.",long_drive_rest:"Viaje muy largo: planifica descansos y considera dividir el trayecto.",check_speed_limits:"La velocidad media implícita es alta: revisa los límites y tu estimación de tiempo.",check_official:"Consulta la información oficial de tráfico y estado de la carretera antes de salir.",tolls_change:"Peajes y combustible cambian de precio: confirma los valores actuales.",weather_and_works:"El clima y las obras pueden cambiar el tiempo y la seguridad en cualquier ruta."}};
let lang=localStorage.getItem("ara1071-lang")||"en"; if(!I18N[lang])lang="en";
let routes=[],data=null;
function esc(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}
function collect(){const fs=document.querySelectorAll("#routes fieldset");if(!fs.length)return;
 routes=[...fs].map(f=>({route:f.querySelector(".f-name").value,distance_km:+f.querySelector(".f-distance").value,toll:+f.querySelector(".f-toll").value,pavement:+f.querySelector(".f-pavement").value,stops:+f.querySelector(".f-stops").value,minutes:+f.querySelector(".f-minutes").value}));}
function renderForm(){const t=I18N[lang];
 document.getElementById("routes").innerHTML=routes.map((r,i)=>
 '<fieldset><legend>'+t.route+' '+(i+1)+'</legend><label>'+t.route+'<input class="f-name" value="'+esc(r.route)+'"></label>'+
 '<div class="frow">'+
 '<label>'+t.distance+'<input class="f-distance" type="number" step="1" min="1" value="'+r.distance_km+'"></label>'+
 '<label>'+t.toll+'<input class="f-toll" type="number" step="0.01" min="0" value="'+r.toll+'"></label>'+
 '<label>'+t.pavement+'<input class="f-pavement" type="number" step="0.1" min="0" max="10" value="'+r.pavement+'"></label>'+
 '<label>'+t.stops+'<input class="f-stops" type="number" step="1" min="0" value="'+r.stops+'"></label>'+
 '<label>'+t.minutes+'<input class="f-minutes" type="number" step="1" min="1" value="'+r.minutes+'"></label>'+
 '</div><button class="btn ghost small" data-remove="'+i+'">'+t.remove+'</button></fieldset>').join("");
 document.querySelectorAll("[data-remove]").forEach(b=>b.onclick=()=>{collect();routes.splice(+b.dataset.remove,1);renderForm();});}
function mini(label,val,max){return '<div>'+label+'<b>'+val.toFixed(2)+'</b><div class="bar"><i style="width:'+(val/max*100)+'%"></i></div></div>';}
function render(){if(!data)return;const t=I18N[lang];
 document.getElementById("results").innerHTML=data.ranking.map((a,i)=>{
  const tags=[a.cheapest?t.cheapest:"",a.fastest?t.fastest:"",a.best_pavement?t.bestpavement:""].filter(Boolean)
   .map(x=>'<span class="tag">'+x+'</span>').join("");
  const warn=a.warnings.length?'<p class="warn"><strong>'+t.warnings+':</strong> '+a.warnings.map(w=>t[w]).join(" ")+'</p>'
   :'<p class="warn">'+t.nowarnings+'</p>';
  return '<article class="route'+(i===0?" win":"")+'"><h3><span>'+esc(a.route)+(i===0?' <span class="badge">'+t.recommended+'</span>':"")+'</span>'+
  '<span class="big">'+a.score.toFixed(1)+'</span></h3><div class="bar"><i style="width:'+a.score+'%"></i></div>'+
  '<div class="tags">'+tags+'</div><div class="mini">'+
  '<div>'+t.totalcost+'<b>'+a.total_cost.toFixed(2)+'</b>'+a.cost_per_km.toFixed(2)+' '+t.perkm+'</div>'+
  '<div>'+t.fuelcost+'<b>'+a.fuel_cost.toFixed(2)+'</b>'+a.fuel_litres.toFixed(1)+' · '+t.litres+'</div>'+
  '<div>'+t.toll+'<b>'+a.toll.toFixed(2)+'</b>'+a.distance_km+' km</div>'+
  '<div>'+t.minutes+'<b>'+a.minutes+'</b>'+a.avg_speed_kmh.toFixed(0)+' '+t.avgspeed+'</div>'+
  mini(t.costpts,a.cost_points,40)+mini(t.timepts,a.time_points,30)+
  mini(t.pavpts,a.pavement_points,20)+mini(t.stoppts,a.stops_points,10)+
  '</div>'+warn+'</article>';}).join("");
 document.getElementById("caveatlist").innerHTML=data.caveats.map(c=>"<li>"+t[c]+"</li>").join("");}
function apply(){collect();document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 renderForm();render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1071-lang",lang);apply();});
document.getElementById("add").onclick=()=>{collect();routes.push({route:I18N[lang].route+" "+(routes.length+1),distance_km:300,toll:20,pavement:7,stops:2,minutes:300});renderForm();};
document.getElementById("run").onclick=async()=>{collect();try{
 const body={fuel_price:+document.getElementById("fuel_price").value,consumption_km_l:+document.getElementById("consumption").value,routes:routes};
 const r=await fetch("/api/compare",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;
 document.getElementById("fuel_price").value=d.fuel_price;
 document.getElementById("consumption").value=d.consumption_km_l;
 routes=d.ranking.map(a=>({route:a.route,distance_km:a.distance_km,toll:a.toll,pavement:a.pavement,stops:a.stops,minutes:a.minutes}));
 apply();});
apply();
</script></body></html>
"##;
