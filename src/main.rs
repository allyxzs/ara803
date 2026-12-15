use ara803::{grafico, midi, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 803 Música Generativa — do riff à mixagem, na sua máquina.

Uso:
  ara803 demo [--json]                 demonstração determinística (C, semente 42)
  ara803 grafico [arquivo]             piano-roll SVG da demo
  ara803 serve [--porta 8030]          caixa de música em 127.0.0.1:8030
  ara803 compor [--tom C] [--semente 42] [--bpm 96] [--compassos 4]
                [--progressao I-V-vi-IV] [--midi saida.mid] [--wav saida.wav]
  ara803 acordes [--tom C] [--progressao I-V-vi-IV]
  ara803 --version | --help
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn imprimir(c: &nucleo::Composicao) {
    println!("Tom {} · progressão {} · semente {} · {} BPM · {} compassos · {:.1} s",
        c.tom, c.progressao, c.semente, c.bpm, c.compassos, c.duracao_s());
    for a in &c.acordes {
        println!("  {} = {} ({} · {})", a.grau, a.nome, a.qualidade, a.funcao);
    }
    println!("Eventos: {} no total — melodia {}, acordes {}, baixo {}, bateria {}",
        c.eventos.len(), c.contar("melodia"), c.contar("acorde"),
        c.contar("baixo"), c.contar("bateria"));
    println!("Melodia: {}", c.melodia().join(" "));
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let c = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::composicao_json(&c));
            } else {
                println!("ARA 803 · Música Generativa — demo determinística");
                imprimir(&c);
            }
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pasta) = std::path::Path::new(&arquivo).parent() {
                if !pasta.as_os_str().is_empty() {
                    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&arquivo, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8030);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("compor") => {
            let tom = valor(&args, "--tom").unwrap_or_else(|| "C".into());
            let progressao = valor(&args, "--progressao")
                .unwrap_or_else(|| "I-V-vi-IV".into());
            let semente: u64 = valor(&args, "--semente")
                .map(|v| v.parse().map_err(|_| "semente inválida".to_string()))
                .transpose()?
                .unwrap_or(42);
            let bpm: u32 = valor(&args, "--bpm")
                .map(|v| v.parse().map_err(|_| "bpm inválido".to_string()))
                .transpose()?
                .unwrap_or(96);
            let compassos: u32 = valor(&args, "--compassos")
                .map(|v| v.parse().map_err(|_| "compassos inválido".to_string()))
                .transpose()?
                .unwrap_or(4);
            let c = nucleo::compor(&tom, semente, bpm, compassos, &progressao)?;
            imprimir(&c);
            if let Some(mid) = valor(&args, "--midi") {
                let bytes = midi::escrever_midi(&c);
                std::fs::write(&mid, &bytes).map_err(|e| e.to_string())?;
                println!("MIDI escrito em {mid} ({} bytes)", bytes.len());
            }
            if let Some(wav) = valor(&args, "--wav") {
                let bytes = midi::renderizar_wav(&c);
                std::fs::write(&wav, &bytes).map_err(|e| e.to_string())?;
                println!("WAV escrito em {wav} ({} bytes)", bytes.len());
            }
        }
        Some("acordes") => {
            let tom = valor(&args, "--tom").unwrap_or_else(|| "C".into());
            let progressao = valor(&args, "--progressao")
                .unwrap_or_else(|| "I-V-vi-IV".into());
            let (raiz, menor) = nucleo::parse_tom(&tom)?;
            println!("Progressão {progressao} em {}:", nucleo::nome_tom(raiz, menor));
            for a in nucleo::analisar_progressao(raiz, menor, &progressao)? {
                let triade: Vec<String> =
                    a.triade(4).iter().map(|n| nucleo::nome_nota(*n)).collect();
                println!("  {:4} {:5} {:8} {:16} tríade {}",
                    a.grau, a.nome, a.qualidade, a.funcao, triade.join("-"));
            }
        }
        Some("--version") | Some("-V") => {
            println!("ARA 803 Música Generativa {VERSAO}");
        }
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
