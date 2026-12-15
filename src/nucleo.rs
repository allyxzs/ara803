//! Núcleo do ARA 803 — composição generativa determinística, só stdlib.
//! Escalas/modos, progressões de acordes, melodia com semente, baixo e
//! bateria. Mesma semente, mesma música, sempre — sem rede e sem crates.

pub const PPQ: u32 = 480; // ticks por semínima
pub const NOMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

pub fn nome_nota(midi: u8) -> String {
    format!("{}{}", NOMES[(midi % 12) as usize], midi / 12 - 1)
}

/// "C" -> (0, maior), "Am" -> (9, menor), "F#" -> (6, maior), "Bb" -> (10, maior)
pub fn parse_tom(texto: &str) -> Result<(i32, bool), String> {
    let t = texto.trim();
    if t.is_empty() {
        return Err("tom vazio".into());
    }
    let mut chars = t.chars();
    let base: i32 = match chars.next().unwrap().to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return Err(format!("tom inválido: {texto}")),
    };
    let resto: String = chars.collect();
    let (acidente, resto) = if let Some(r) = resto.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = resto.strip_prefix('b') {
        (-1, r)
    } else {
        (0, resto.as_str())
    };
    let menor = match resto {
        "" | "maior" => false,
        "m" | "menor" | "min" => true,
        _ => return Err(format!("tom inválido: {texto}")),
    };
    Ok(((base + acidente).rem_euclid(12), menor))
}

pub fn nome_tom(raiz: i32, menor: bool) -> String {
    format!("{}{}", NOMES[raiz.rem_euclid(12) as usize], if menor { "m" } else { "" })
}

/// Semitons da escala (maior natural ou menor natural) a partir da raiz.
pub fn escala(menor: bool) -> [i32; 7] {
    if menor {
        [0, 2, 3, 5, 7, 8, 10]
    } else {
        [0, 2, 4, 5, 7, 9, 11]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Acorde {
    pub grau: String,
    pub nome: String,
    pub raiz: i32, // classe de altura 0..11
    pub qualidade: &'static str, // "maior" | "menor" | "diminuto"
    pub funcao: &'static str,
}

impl Acorde {
    /// Notas da tríade com a raiz na oitava indicada (MIDI).
    pub fn triade(&self, oitava: i32) -> [u8; 3] {
        let base = (oitava + 1) * 12 + self.raiz;
        let terca = if self.qualidade == "maior" { 4 } else { 3 };
        let quinta = if self.qualidade == "diminuto" { 6 } else { 7 };
        [base as u8, (base + terca) as u8, (base + quinta) as u8]
    }
}

fn grau_para_numero(grau: &str) -> Option<usize> {
    match grau.to_ascii_uppercase().as_str() {
        "I" => Some(1),
        "II" => Some(2),
        "III" => Some(3),
        "IV" => Some(4),
        "V" => Some(5),
        "VI" => Some(6),
        "VII" => Some(7),
        _ => None,
    }
}

/// Analisa uma progressão ("I-V-vi-IV") num tom: nome, qualidade e função
/// de cada acorde. Caixa do numeral indica a qualidade (vi = menor).
pub fn analisar_progressao(raiz: i32, menor: bool, progressao: &str) -> Result<Vec<Acorde>, String> {
    let graus_escala = escala(menor);
    let mut acordes = Vec::new();
    for parte in progressao.split('-') {
        let g = parte.trim();
        let diminuto = g.ends_with('°') || g.ends_with("dim");
        let limpo = g.trim_end_matches('°').trim_end_matches("dim");
        let numero = grau_para_numero(limpo)
            .ok_or_else(|| format!("grau inválido na progressão: {g}"))?;
        let qualidade = if diminuto {
            "diminuto"
        } else if limpo.chars().all(|c| c.is_lowercase()) {
            "menor"
        } else {
            "maior"
        };
        let raiz_acorde = (raiz + graus_escala[numero - 1]).rem_euclid(12);
        let sufixo = match qualidade {
            "menor" => "m",
            "diminuto" => "°",
            _ => "",
        };
        let funcao = match (numero, menor) {
            (1, _) => "tônica",
            (5, _) => "dominante",
            (4, _) => "subdominante",
            (6, false) => "relativa menor",
            (3, true) => "relativa maior",
            (2, _) => "supertônica",
            (7, _) => "sensível",
            _ => "mediante",
        };
        acordes.push(Acorde {
            grau: g.to_string(),
            nome: format!("{}{}", NOMES[raiz_acorde as usize], sufixo),
            raiz: raiz_acorde,
            qualidade,
            funcao,
        });
    }
    if acordes.is_empty() {
        return Err("progressão vazia".into());
    }
    Ok(acordes)
}

/// PRNG xorshift64 — determinístico e sem dependência.
pub struct Sorteio(pub u64);

impl Sorteio {
    pub fn novo(semente: u64) -> Self {
        Sorteio(if semente == 0 { 0x9E3779B97F4A7C15 } else { semente ^ 0xA803 })
    }
    pub fn proximo(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Inteiro em [0, n).
    pub fn faixa(&mut self, n: u64) -> u64 {
        self.proximo() % n
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub inicio: u32, // ticks
    pub duracao: u32,
    pub nota: u8,
    pub velocidade: u8,
    pub canal: u8, // 0 melodia, 1 acordes, 2 baixo, 9 bateria
    pub tipo: &'static str,
}

#[derive(Debug, Clone)]
pub struct Composicao {
    pub tom: String,
    pub raiz: i32,
    pub menor: bool,
    pub semente: u64,
    pub bpm: u32,
    pub compassos: u32,
    pub progressao: String,
    pub acordes: Vec<Acorde>,
    pub eventos: Vec<Evento>,
}

impl Composicao {
    pub fn duracao_s(&self) -> f64 {
        self.compassos as f64 * 4.0 * 60.0 / self.bpm as f64
    }
    pub fn contar(&self, tipo: &str) -> usize {
        self.eventos.iter().filter(|e| e.tipo == tipo).count()
    }
    pub fn melodia(&self) -> Vec<String> {
        self.eventos
            .iter()
            .filter(|e| e.tipo == "melodia")
            .map(|e| nome_nota(e.nota))
            .collect()
    }
}

/// Compõe: um acorde por compasso (progressão repetida), melodia por
/// passeio aleatório na escala com a semente, baixo raiz/quinta e bateria.
pub fn compor(
    tom: &str,
    semente: u64,
    bpm: u32,
    compassos: u32,
    progressao: &str,
) -> Result<Composicao, String> {
    let (raiz, menor) = parse_tom(tom)?;
    if !(40..=240).contains(&bpm) {
        return Err("bpm fora de 40..=240".into());
    }
    if !(1..=64).contains(&compassos) {
        return Err("compassos fora de 1..=64".into());
    }
    let acordes = analisar_progressao(raiz, menor, progressao)?;
    let graus = escala(menor);
    let mut rng = Sorteio::novo(semente);
    let mut eventos = Vec::new();
    let mut grau_melodia: i32 = 7; // começa na tônica uma oitava acima
    for compasso in 0..compassos {
        let acorde = &acordes[(compasso as usize) % acordes.len()];
        let base = compasso * 4 * PPQ;
        // acorde sustentado (canal 1)
        for nota in acorde.triade(3) {
            eventos.push(Evento { inicio: base, duracao: 4 * PPQ, nota,
                velocidade: 52, canal: 1, tipo: "acorde" });
        }
        // baixo: raiz nos tempos 1 e 3, quinta no 4 (canal 2)
        let raiz_baixo = (2 + 1) * 12 + acorde.raiz;
        for (tempo, nota) in [(0, raiz_baixo), (2, raiz_baixo), (3, raiz_baixo + 7)] {
            eventos.push(Evento { inicio: base + tempo * PPQ, duracao: PPQ * 9 / 10,
                nota: nota as u8, velocidade: 84, canal: 2, tipo: "baixo" });
        }
        // bateria (canal 9): bumbo 1/3, caixa 2/4, chimbal em colcheias
        for tempo in [0u32, 2] {
            eventos.push(Evento { inicio: base + tempo * PPQ, duracao: PPQ / 2,
                nota: 36, velocidade: 100, canal: 9, tipo: "bateria" });
        }
        for tempo in [1u32, 3] {
            eventos.push(Evento { inicio: base + tempo * PPQ, duracao: PPQ / 2,
                nota: 38, velocidade: 92, canal: 9, tipo: "bateria" });
        }
        for colcheia in 0..8u32 {
            eventos.push(Evento { inicio: base + colcheia * PPQ / 2, duracao: PPQ / 4,
                nota: 42, velocidade: if colcheia % 2 == 0 { 64 } else { 44 },
                canal: 9, tipo: "bateria" });
        }
        // melodia: 8 colcheias, passeio na escala, pausas e notas longas
        let mut colcheia = 0u32;
        while colcheia < 8 {
            let sorteio = rng.faixa(100);
            if sorteio < 18 {
                colcheia += 1; // pausa
                continue;
            }
            let passo = match rng.faixa(7) {
                0 => -2,
                1 | 2 => -1,
                3 => 0,
                4 | 5 => 1,
                _ => 2,
            };
            grau_melodia = (grau_melodia + passo).clamp(0, 13);
            let dur_colcheias = if sorteio >= 82 && colcheia < 7 { 2 } else { 1 };
            let oitava = grau_melodia / 7;
            let nota = (if raiz <= 5 { 60 } else { 48 }) + raiz + graus[(grau_melodia % 7) as usize] + 12 * oitava;
            eventos.push(Evento {
                inicio: base + colcheia * PPQ / 2,
                duracao: dur_colcheias * PPQ / 2 * 9 / 10,
                nota: nota as u8,
                velocidade: 78 + rng.faixa(24) as u8,
                canal: 0,
                tipo: "melodia",
            });
            colcheia += dur_colcheias;
        }
    }
    eventos.sort_by_key(|e| (e.inicio, e.canal, e.nota));
    Ok(Composicao {
        tom: nome_tom(raiz, menor),
        raiz,
        menor,
        semente,
        bpm,
        compassos,
        progressao: progressao.to_string(),
        acordes,
        eventos,
    })
}

pub fn demo() -> Composicao {
    compor("C", 42, 96, 4, "I-V-vi-IV").expect("demo válida")
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn composicao_json(c: &Composicao) -> String {
    let acordes: Vec<String> = c
        .acordes
        .iter()
        .map(|a| format!(
            "{{\"grau\":\"{}\",\"nome\":\"{}\",\"qualidade\":\"{}\",\"funcao\":\"{}\"}}",
            escapar(&a.grau), a.nome, a.qualidade, a.funcao))
        .collect();
    let eventos: Vec<String> = c
        .eventos
        .iter()
        .map(|e| format!(
            "{{\"inicio\":{},\"duracao\":{},\"nota\":{},\"nome\":\"{}\",\"velocidade\":{},\"canal\":{},\"tipo\":\"{}\"}}",
            e.inicio, e.duracao, e.nota, nome_nota(e.nota), e.velocidade, e.canal, e.tipo))
        .collect();
    format!(
        "{{\"tom\":\"{}\",\"semente\":{},\"bpm\":{},\"compassos\":{},\"progressao\":\"{}\",\"duracao_s\":{:.2},\"acordes\":[{}],\"eventos\":[{}]}}",
        c.tom, c.semente, c.bpm, c.compassos, escapar(&c.progressao),
        c.duracao_s(), acordes.join(","), eventos.join(","))
}
