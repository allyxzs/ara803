//! Exportação MIDI (SMF formato 0) e WAV sintetizado, bytes à mão.

use crate::nucleo::{Composicao, Evento, PPQ, Sorteio};

fn vlq(mut valor: u32, saida: &mut Vec<u8>) {
    let mut pilha = vec![(valor & 0x7F) as u8];
    valor >>= 7;
    while valor > 0 {
        pilha.push(((valor & 0x7F) | 0x80) as u8);
        valor >>= 7;
    }
    saida.extend(pilha.iter().rev());
}

/// MIDI padrão formato 0: uma trilha, canais 0/1/2/9, tempo e 4/4.
pub fn escrever_midi(c: &Composicao) -> Vec<u8> {
    let mut trilha: Vec<u8> = Vec::new();
    // nome da trilha
    trilha.extend([0x00, 0xFF, 0x03]);
    let nome = format!("ARA 803 {} semente {}", c.tom, c.semente);
    vlq(nome.len() as u32, &mut trilha);
    trilha.extend(nome.bytes());
    // compasso 4/4
    trilha.extend([0x00, 0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08]);
    // andamento (microssegundos por semínima)
    let mpq = 60_000_000 / c.bpm;
    trilha.extend([0x00, 0xFF, 0x51, 0x03,
        (mpq >> 16) as u8, (mpq >> 8) as u8, mpq as u8]);
    // programas: piano, cordas, baixo elétrico
    for (canal, programa) in [(0u8, 0u8), (1, 48), (2, 33)] {
        trilha.extend([0x00, 0xC0 | canal, programa]);
    }
    // eventos note on/off ordenados (off antes de on no mesmo tick)
    let mut lista: Vec<(u32, u8, u8, u8)> = Vec::new(); // tick, status, nota, vel
    for e in &c.eventos {
        lista.push((e.inicio, 0x90 | e.canal, e.nota, e.velocidade));
        lista.push((e.inicio + e.duracao, 0x80 | e.canal, e.nota, 0));
    }
    lista.sort_by_key(|(tick, status, nota, _)| (*tick, status & 0xF0, *nota));
    let mut ultimo = 0u32;
    for (tick, status, nota, vel) in lista {
        vlq(tick - ultimo, &mut trilha);
        ultimo = tick;
        trilha.extend([status, nota, vel]);
    }
    trilha.extend([0x00, 0xFF, 0x2F, 0x00]); // fim da trilha

    let mut saida = Vec::new();
    saida.extend(b"MThd");
    saida.extend(6u32.to_be_bytes());
    saida.extend(0u16.to_be_bytes()); // formato 0
    saida.extend(1u16.to_be_bytes()); // uma trilha
    saida.extend((PPQ as u16).to_be_bytes());
    saida.extend(b"MTrk");
    saida.extend((trilha.len() as u32).to_be_bytes());
    saida.extend(trilha);
    saida
}

pub const TAXA_WAV: u32 = 22050;

fn freq(nota: u8) -> f64 {
    440.0 * 2f64.powf((nota as f64 - 69.0) / 12.0)
}

fn renderizar_evento(mix: &mut [f64], e: &Evento, seg_por_tick: f64) {
    let ini = (e.inicio as f64 * seg_por_tick * TAXA_WAV as f64) as usize;
    let dur_s = e.duracao as f64 * seg_por_tick;
    let n = (dur_s * TAXA_WAV as f64) as usize;
    let amp = e.velocidade as f64 / 127.0;
    let mut ruido = Sorteio::novo(803 + e.inicio as u64);
    for i in 0..n {
        if ini + i >= mix.len() {
            break;
        }
        let t = i as f64 / TAXA_WAV as f64;
        let env = (1.0 - t / dur_s).powf(1.5) * (t * 200.0).min(1.0);
        let valor = if e.canal == 9 {
            match e.nota {
                36 => { // bumbo: seno caindo de 120 para 50 Hz
                    let f = 50.0 + 70.0 * (-t * 30.0).exp();
                    (2.0 * std::f64::consts::PI * f * t).sin() * (-t * 18.0).exp()
                }
                38 => { // caixa: ruído + corpo
                    let r = (ruido.proximo() % 2000) as f64 / 1000.0 - 1.0;
                    (0.7 * r + 0.3 * (2.0 * std::f64::consts::PI * 190.0 * t).sin())
                        * (-t * 28.0).exp()
                }
                _ => { // chimbal: ruído curto e agudo
                    let r = (ruido.proximo() % 2000) as f64 / 1000.0 - 1.0;
                    r * (-t * 90.0).exp() * 0.6
                }
            }
        } else {
            let f = freq(e.nota);
            let base = (2.0 * std::f64::consts::PI * f * t).sin()
                + 0.3 * (4.0 * std::f64::consts::PI * f * t).sin()
                + 0.12 * (6.0 * std::f64::consts::PI * f * t).sin();
            let ganho = match e.tipo {
                "acorde" => 0.16,
                "baixo" => 0.42,
                _ => 0.34,
            };
            base * env * ganho
        };
        mix[ini + i] += valor * amp;
    }
}

/// WAV PCM 16 bits mono com a composição sintetizada (seno + envelope).
pub fn renderizar_wav(c: &Composicao) -> Vec<u8> {
    let seg_por_tick = 60.0 / c.bpm as f64 / PPQ as f64;
    let total_s = c.duracao_s() + 0.3;
    let mut mix = vec![0.0f64; (total_s * TAXA_WAV as f64) as usize];
    for e in &c.eventos {
        renderizar_evento(&mut mix, e, seg_por_tick);
    }
    let pico = mix.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
    let dados: Vec<u8> = mix
        .iter()
        .flat_map(|v| {
            let s = (v / pico * 0.85 * 32767.0).round() as i16;
            s.to_le_bytes()
        })
        .collect();
    let mut saida = Vec::new();
    saida.extend(b"RIFF");
    saida.extend((36 + dados.len() as u32).to_le_bytes());
    saida.extend(b"WAVEfmt ");
    saida.extend(16u32.to_le_bytes());
    saida.extend(1u16.to_le_bytes()); // PCM
    saida.extend(1u16.to_le_bytes()); // mono
    saida.extend(TAXA_WAV.to_le_bytes());
    saida.extend((TAXA_WAV * 2).to_le_bytes());
    saida.extend(2u16.to_le_bytes());
    saida.extend(16u16.to_le_bytes());
    saida.extend(b"data");
    saida.extend((dados.len() as u32).to_le_bytes());
    saida.extend(dados);
    saida
}
