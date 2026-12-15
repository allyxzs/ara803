#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a caixa de música
com os furos reais da demo (lidos de `ara803 demo --json`); o GIF gira
a manivela e acende os furos conforme a linha de leitura passa."""
import json
import math
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
FUNDO, MADEIRA, MADEIRA_ESC, LATAO, LATAO_ESC, CREME, TINTA, AMBAR = (
    (23, 16, 8), (93, 61, 34), (56, 34, 15), (201, 151, 63),
    (184, 137, 47), (242, 227, 194), (56, 34, 15), (232, 179, 75))


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
                    else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(d, progresso=0.0):
    im = Image.new("RGB", (W, H), FUNDO)
    dr = ImageDraw.Draw(im)
    dr.rounded_rectangle([24, 18, W - 24, H - 18], 16, fill=MADEIRA,
                         outline=(36, 22, 8), width=4)
    dr.text((52, 48), "Caixa de Música · ARA 803", font=fonte(25, True), fill=CREME)
    dr.text((W - 52, 48), "127.0.0.1:8030", font=fonte(14), fill=(201, 168, 106), anchor="ra")
    # janela com o rolo perfurado
    dr.rounded_rectangle([52, 76, W - 52, 316], 10, fill=(29, 18, 8), outline=(0, 0, 0), width=3)
    rx0, rx1, ry0, ry1 = 110, 660, 100, 252
    for i in range(0, rx1 - rx0, 26):
        cor = LATAO if (i // 26) % 2 == 0 else LATAO_ESC
        dr.rectangle([rx0 + i, ry0, min(rx0 + i + 26, rx1), ry1], fill=cor)
    dr.rounded_rectangle([rx0, ry0, rx1, ry1], 26, outline=(120, 84, 20), width=3)
    notas = [e for e in d["eventos"] if e["canal"] != 9]
    total = d["compassos"] * 4 * 480
    min_n = min(e["nota"] for e in notas)
    max_n = max(e["nota"] for e in notas)
    leitura_x = rx0 + progresso * (rx1 - rx0)
    for e in notas:
        x = rx0 + e["inicio"] / total * (rx1 - rx0)
        y = ry0 + 12 + (max_n - e["nota"]) / (max_n - min_n + 1) * (ry1 - ry0 - 24)
        aceso = abs(x - leitura_x) < 14
        cor = (255, 233, 176) if aceso else TINTA
        r = 6 if e["tipo"] == "melodia" else 4
        dr.ellipse([x - r, y - r, x + r, y + r], fill=cor)
    dr.line([leitura_x, ry0 - 8, leitura_x, ry1 + 8], fill=AMBAR, width=3)
    # pente de aço
    for i in range(24):
        x = 130 + i * 21
        dr.rectangle([x, 268, x + 16, 302], fill=(216, 216, 220), outline=(120, 124, 130))
    # manivela girando
    cx, cy = 724, 196
    ang = progresso * math.pi * 4
    px, py = cx + 40 * math.cos(ang), cy + 40 * math.sin(ang)
    dr.line([cx, cy, px, py], fill=(143, 146, 153), width=8)
    dr.ellipse([cx - 10, cy - 10, cx + 10, cy + 10], fill=(143, 146, 153))
    dr.ellipse([px - 13, py - 13, px + 13, py + 13], fill=MADEIRA_ESC, outline=CREME, width=2)
    # etiqueta com os dados reais
    dr.rounded_rectangle([52, 332, W - 52, 396], 4, fill=CREME)
    acordes = " → ".join(f"{a['nome']} ({a['grau']})" for a in d["acordes"])
    dr.text((W // 2, 352), f"Rolo em {d['tom']} · {acordes}",
            font=fonte(17, True), fill=TINTA, anchor="mm")
    dr.text((W // 2, 378),
            f"semente {d['semente']} · {d['bpm']} BPM · {len(d['eventos'])} eventos · {d['duracao_s']} s",
            font=fonte(15), fill=TINTA, anchor="mm")
    dr.text((W // 2, 424), "mesma semente, mesmo rolo — MIDI e WAV pela CLI",
            font=fonte(14), fill=(201, 168, 106), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin", "ara803"), "demo", "--json"],
                           capture_output=True, text=True, check=True).stdout
    d = json.loads(saida)
    assets = os.path.join(raiz, "assets")
    os.makedirs(assets, exist_ok=True)
    cena(d, progresso=0.35).save(os.path.join(assets, "print.png"))
    quadros = [cena(d, progresso=i / 12) for i in range(12)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=220, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
