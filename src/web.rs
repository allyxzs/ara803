//! UI-objeto do ARA 803: uma caixa de música de madeira com rolo
//! perfurado de latão, pente de aço e manivela que gira ao tocar.
//! Reprodução via WebAudio do cliente; tudo inline, sem CDN.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 803 · Música Generativa — caixa de música</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#171008;color:#f2e3c2;
font-family:Georgia,'Times New Roman',serif;padding:20px}
.caixa{max-width:960px;margin:0 auto;background:linear-gradient(180deg,#5d3d22,#4a2f18 55%,#38220f);
border:4px solid #241608;border-radius:16px;padding:22px 26px 26px;
box-shadow:0 20px 44px #000c,inset 0 2px 0 #ffffff33}
.tampa{display:flex;justify-content:space-between;align-items:baseline}
.tampa h1{margin:0;font-size:26px;letter-spacing:1px}
.tampa span{color:#c9a86a;font-size:13px;font-style:italic}
.janela{position:relative;margin-top:16px;background:#1d1208;border:3px inset #000;
border-radius:10px;height:250px;overflow:hidden}
.rolo{position:absolute;left:70px;right:70px;top:34px;height:150px;border-radius:75px/18px;
background:repeating-linear-gradient(90deg,#c9973f 0 26px,#b8892f 26px 52px);
box-shadow:inset 0 18px 24px #fff8,inset 0 -22px 26px #0009;overflow:hidden}
.furo{position:absolute;width:9px;height:9px;border-radius:50%;background:#241608;
box-shadow:inset 0 1px 2px #000,0 1px 0 #ffe9b0}
.linha-leitura{position:absolute;left:50%;top:26px;bottom:56px;width:3px;background:#e8b34b;opacity:.85}
.pente{position:absolute;left:90px;right:90px;bottom:26px;height:34px;display:flex;gap:2px}
.dente{flex:1;background:linear-gradient(180deg,#d8d8dc,#8f9299);border-radius:0 0 3px 3px;
transform-origin:top;transition:transform .07s}
.dente.toca{transform:rotateX(38deg);background:#ffe9b0}
.manivela{position:absolute;right:6px;top:78px;width:56px;height:56px}
.manivela .braco{position:absolute;left:26px;top:26px;width:34px;height:7px;background:#8f9299;
border-radius:4px;transform-origin:0 50%}
.manivela .punho{position:absolute;width:16px;height:16px;border-radius:50%;
background:radial-gradient(circle at 35% 35%,#a9743f,#5d3d22)}
.girando .braco{animation:gira 2.5s linear infinite}
@keyframes gira{from{transform:rotate(0)}to{transform:rotate(360deg)}}
.etiqueta{background:#f2e3c2;color:#38220f;border-radius:4px;padding:12px 16px;margin-top:16px;
transform:rotate(-.5deg);box-shadow:0 5px 12px #0009;font-size:15px}
.controles{display:flex;gap:14px;flex-wrap:wrap;align-items:end;margin-top:16px}
.controles label{font-size:13px;color:#c9a86a;display:flex;flex-direction:column;gap:4px}
select,input{background:#241608;color:#f2e3c2;border:1px solid #c9a86a;border-radius:5px;
padding:7px;font:inherit}
button{background:linear-gradient(180deg,#e8b34b,#c9973f);color:#38220f;border:2px solid #241608;
border-radius:8px;padding:10px 18px;font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #241608}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #241608}
.rodape{margin-top:14px;color:#c9a86a;font-size:13px;font-style:italic}
</style></head><body>
<div class="caixa">
 <div class="tampa"><h1>Caixa de Música · ARA 803</h1><span>do riff à mixagem · 127.0.0.1:8030</span></div>
 <div class="janela" id="janela">
   <div class="rolo" id="rolo"></div>
   <div class="linha-leitura"></div>
   <div class="pente" id="pente"></div>
   <div class="manivela" id="manivela"><div class="braco"><div class="punho" style="right:-8px;top:-5px"></div></div></div>
 </div>
 <div class="etiqueta" id="etiqueta">dando corda…</div>
 <div class="controles">
   <label>tom <select id="tom"><option>C</option><option>G</option><option>D</option><option>F</option><option>Am</option><option>Em</option><option>Dm</option></select></label>
   <label>progressão <select id="progressao"><option>I-V-vi-IV</option><option>vi-IV-I-V</option><option>I-IV-V-I</option><option>ii-V-I</option><option>I-vi-IV-V</option></select></label>
   <label>semente <input id="semente" type="number" value="42" min="0" max="999999" style="width:100px"></label>
   <label> andamento <input id="bpm" type="range" min="60" max="160" value="96"></label>
   <button id="compor">COMPOR NOVO ROLO</button>
   <button id="tocar">▶ GIRAR A MANIVELA</button>
   <button id="parar">■ PARAR</button>
 </div>
 <div class="rodape">cada furo do rolo é uma nota da composição; a mesma semente sempre perfura o mesmo rolo. MIDI e WAV saem pela CLI: <code>ara803 compor --midi saida.mid --wav saida.wav</code></div>
</div>
<script>
const $=id=>document.getElementById(id);
let comp=null,ctx=null,timers=[],fontes=[];
$("pente").innerHTML=Array.from({length:24},(_,i)=>`<div class="dente" id="dente-${i}"></div>`).join("");
function desenharRolo(){ const rolo=$("rolo"); rolo.innerHTML="";
  const notas=comp.eventos.filter(e=>e.canal!==9);
  const min=Math.min(...notas.map(e=>e.nota)),max=Math.max(...notas.map(e=>e.nota));
  const total=comp.compassos*4*480;
  for(const e of notas){ const f=document.createElement("div"); f.className="furo";
    f.style.left=(e.inicio/total*96+1)+"%";
    f.style.top=(8+(max-e.nota)/(max-min+1)*82)+"%";
    if(e.tipo==="melodia") f.style.background="#38220f";
    f.title=e.nome+" ("+e.tipo+")"; rolo.appendChild(f); }
  $("etiqueta").textContent=`Rolo em ${comp.tom} · progressão ${comp.progressao} (${comp.acordes.map(a=>a.nome+" "+a.grau).join(" → ")}) · semente ${comp.semente} · ${comp.bpm} BPM · ${comp.eventos.length} eventos em ${comp.duracao_s}s`; }
async function compor(){ const r=await fetch("/api/compor",{method:"POST",
    headers:{"Content-Type":"application/json"},
    body:JSON.stringify({tom:$("tom").value,progressao:$("progressao").value,
      semente:+$("semente").value,bpm:+$("bpm").value,compassos:4})});
  comp=await r.json(); desenharRolo(); }
function nota(freq,quando,dur,ganho,tipo){ const o=ctx.createOscillator(),g=ctx.createGain();
  o.type=tipo; o.frequency.value=freq;
  g.gain.setValueAtTime(0,quando); g.gain.linearRampToValueAtTime(ganho,quando+.01);
  g.gain.exponentialRampToValueAtTime(.0001,quando+dur);
  o.connect(g).connect(ctx.destination); o.start(quando); o.stop(quando+dur+.05); fontes.push(o); }
function ruido(quando,dur,ganho,agudo){ const n=ctx.sampleRate*dur,buf=ctx.createBuffer(1,n,ctx.sampleRate),
  ch=buf.getChannelData(0); for(let i=0;i<n;i++) ch[i]=(Math.random()*2-1)*(1-i/n);
  const f=ctx.createBiquadFilter(); f.type="highpass"; f.frequency.value=agudo;
  const g=ctx.createGain(); g.gain.value=ganho;
  const s=ctx.createBufferSource(); s.buffer=buf; s.connect(f).connect(g).connect(ctx.destination);
  s.start(quando); fontes.push(s); }
$("tocar").onclick=async()=>{ parar(); ctx=ctx||new (window.AudioContext||window.webkitAudioContext)();
  await ctx.resume(); $("janela").classList.add("girando");
  const segTick=60/comp.bpm/480, t0=ctx.currentTime+.1;
  for(const e of comp.eventos){ const quando=t0+e.inicio*segTick, dur=e.duracao*segTick;
    const freq=440*Math.pow(2,(e.nota-69)/12), vel=e.velocidade/127;
    if(e.canal===9){ if(e.nota===36) nota(90,quando,.18,.5*vel,"sine");
      else ruido(quando,e.nota===38?.14:.05,(e.nota===38?.35:.14)*vel,e.nota===38?1200:6000); }
    else nota(freq,quando,Math.max(dur,.12),
      (e.tipo==="melodia"?.24:e.tipo==="baixo"?.3:.1)*vel,
      e.tipo==="melodia"?"triangle":"sine");
    if(e.tipo==="melodia"){ const dente=$("dente-"+((e.nota-48)%24+24)%24);
      timers.push(setTimeout(()=>{dente.classList.add("toca");
        setTimeout(()=>dente.classList.remove("toca"),120);},
        (quando-ctx.currentTime)*1000)); } }
  timers.push(setTimeout(parar,(comp.duracao_s+.4)*1000)); };
function parar(){ $("janela").classList.remove("girando");
  timers.forEach(clearTimeout); timers=[];
  fontes.forEach(f=>{try{f.stop()}catch(e){}}); fontes=[]; }
$("parar").onclick=parar;
$("compor").onclick=async()=>{ parar(); await compor(); };
(async()=>{ comp=await (await fetch("/api/demo")).json(); desenharRolo(); })();
</script></body></html>
"##;

fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    Some(resto[..resto.find('"')?].to_string())
}

fn extrair_numero(corpo: &str, chave: &str) -> Option<u64> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    digitos.parse().ok()
}

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ARA 803 Música Generativa\"}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::composicao_json(&nucleo::demo()),
        ),
        ("POST", "/api/compor") => {
            let tom = extrair_texto(corpo, "tom").unwrap_or_else(|| "C".into());
            let progressao =
                extrair_texto(corpo, "progressao").unwrap_or_else(|| "I-V-vi-IV".into());
            let semente = extrair_numero(corpo, "semente").unwrap_or(42);
            let bpm = extrair_numero(corpo, "bpm").unwrap_or(96) as u32;
            let compassos = extrair_numero(corpo, "compassos").unwrap_or(4) as u32;
            match nucleo::compor(&tom, semente, bpm, compassos, &progressao) {
                Ok(c) => (200, "application/json; charset=utf-8",
                          nucleo::composicao_json(&c)),
                Err(e) => (400, "application/json; charset=utf-8",
                           format!("{{\"erro\":\"{e}\"}}")),
            }
        }
        _ => (404, "application/json; charset=utf-8",
              "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 803 Música Generativa em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = [0u8; 16384];
            let lidos = fluxo.read(&mut buf).unwrap_or(0);
            let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
            let mut linhas = pedido.lines();
            let primeira = linhas.next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len());
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
