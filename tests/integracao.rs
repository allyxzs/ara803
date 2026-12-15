use ara803::{grafico, midi, nucleo, web};

#[test]
fn parse_tom_variantes() {
    assert_eq!(nucleo::parse_tom("C").unwrap(), (0, false));
    assert_eq!(nucleo::parse_tom("Am").unwrap(), (9, true));
    assert_eq!(nucleo::parse_tom("F#").unwrap(), (6, false));
    assert_eq!(nucleo::parse_tom("Bb").unwrap(), (10, false));
    assert!(nucleo::parse_tom("H").is_err());
    assert!(nucleo::parse_tom("").is_err());
}

#[test]
fn escalas_maior_e_menor() {
    assert_eq!(nucleo::escala(false), [0, 2, 4, 5, 7, 9, 11]);
    assert_eq!(nucleo::escala(true), [0, 2, 3, 5, 7, 8, 10]);
}

#[test]
fn progressao_em_c_e_em_g() {
    let c = nucleo::analisar_progressao(0, false, "I-V-vi-IV").unwrap();
    let nomes: Vec<&str> = c.iter().map(|a| a.nome.as_str()).collect();
    assert_eq!(nomes, ["C", "G", "Am", "F"]);
    assert_eq!(c[0].funcao, "tônica");
    assert_eq!(c[1].funcao, "dominante");
    assert_eq!(c[2].qualidade, "menor");
    let g = nucleo::analisar_progressao(7, false, "I-V-vi-IV").unwrap();
    let nomes_g: Vec<&str> = g.iter().map(|a| a.nome.as_str()).collect();
    assert_eq!(nomes_g, ["G", "D", "Em", "C"]);
}

#[test]
fn progressao_menor_e_diminuto() {
    let a = nucleo::analisar_progressao(9, true, "i-iv-V-i").unwrap();
    let nomes: Vec<&str> = a.iter().map(|x| x.nome.as_str()).collect();
    assert_eq!(nomes, ["Am", "Dm", "E", "Am"]);
    let d = nucleo::analisar_progressao(0, false, "vii°").unwrap();
    assert_eq!(d[0].nome, "B°");
    assert_eq!(d[0].qualidade, "diminuto");
    assert!(nucleo::analisar_progressao(0, false, "IX").is_err());
}

#[test]
fn triade_confere() {
    let c = &nucleo::analisar_progressao(0, false, "I").unwrap()[0];
    assert_eq!(c.triade(4), [60, 64, 67]); // C4 E4 G4
    let am = &nucleo::analisar_progressao(0, false, "vi").unwrap()[0];
    assert_eq!(am.triade(4), [69, 72, 76]); // A4 C5 E5
}

#[test]
fn demo_valores_fixos() {
    let c = nucleo::demo();
    assert_eq!(c.tom, "C");
    assert_eq!(c.eventos.len(), 99);
    assert_eq!(c.contar("melodia"), 27);
    assert_eq!(c.contar("acorde"), 12);
    assert_eq!(c.contar("baixo"), 12);
    assert_eq!(c.contar("bateria"), 48);
    assert_eq!(c.duracao_s(), 10.0);
    assert_eq!(c.melodia()[0], "D5");
    assert_eq!(c.melodia()[26], "D5");
}

#[test]
fn composicao_deterministica_por_semente() {
    let a = nucleo::compor("G", 7, 120, 4, "I-V-vi-IV").unwrap();
    let b = nucleo::compor("G", 7, 120, 4, "I-V-vi-IV").unwrap();
    let outra = nucleo::compor("G", 8, 120, 4, "I-V-vi-IV").unwrap();
    assert_eq!(a.eventos, b.eventos);
    assert_ne!(a.melodia(), outra.melodia());
}

#[test]
fn melodia_dentro_da_escala() {
    let c = nucleo::compor("D", 99, 100, 8, "I-IV-V-I").unwrap();
    let graus = nucleo::escala(false);
    for e in c.eventos.iter().filter(|e| e.tipo == "melodia") {
        let classe = (e.nota as i32 - 2).rem_euclid(12);
        assert!(graus.contains(&classe), "nota {} fora de D maior", e.nota);
    }
}

#[test]
fn parametros_invalidos() {
    assert!(nucleo::compor("C", 1, 10, 4, "I").is_err());
    assert!(nucleo::compor("C", 1, 96, 0, "I").is_err());
    assert!(nucleo::compor("H", 1, 96, 4, "I").is_err());
}

#[test]
fn midi_smf_valido() {
    let bytes = midi::escrever_midi(&nucleo::demo());
    assert_eq!(&bytes[0..4], b"MThd");
    assert_eq!(&bytes[8..10], &[0, 0]); // formato 0
    assert_eq!(&bytes[10..12], &[0, 1]); // uma trilha
    assert_eq!(&bytes[12..14], &[0x01, 0xE0]); // 480 PPQ
    assert_eq!(&bytes[14..18], b"MTrk");
    let tamanho = u32::from_be_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    assert_eq!(tamanho as usize, bytes.len() - 22);
    assert_eq!(&bytes[bytes.len() - 3..], &[0xFF, 0x2F, 0x00]); // fim de trilha
    // determinístico
    assert_eq!(bytes, midi::escrever_midi(&nucleo::demo()));
}

#[test]
fn wav_valido() {
    let bytes = midi::renderizar_wav(&nucleo::demo());
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    let taxa = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    assert_eq!(taxa, 22050);
    // 10,3 s de áudio 16 bits mono
    let esperado = 44 + (10.3 * 22050.0) as usize * 2;
    assert!((bytes.len() as i64 - esperado as i64).abs() <= 4);
    // não é silêncio
    assert!(bytes[44..].iter().any(|b| *b != 0));
}

#[test]
fn grafico_deterministico() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("piano-roll"));
    assert!(svg.contains("99 eventos"));
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Caixa de Música"));
    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"semente\":42"));
    let (status, _, corpo) = web::tratar(
        "POST", "/api/compor",
        "{\"tom\":\"Am\",\"progressao\":\"i-iv-V-i\",\"semente\":7,\"bpm\":96,\"compassos\":4}");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"tom\":\"Am\""));
    let (status, _, _) = web::tratar("POST", "/api/compor", "{\"tom\":\"H\"}");
    assert_eq!(status, 400);
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
