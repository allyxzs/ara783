#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif com PIL: a geladeira do
restaurante, potes etiquetados com validade e a prancheta do turno.
Determinístico, offline, sem fonte externa (usa as do sistema)."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
ASSETS = RAIZ / "assets"

AZULEJO = (220, 232, 221)
LINHA_AZULEJO = (185, 207, 188)
INOX = (199, 206, 209)
INOX_ESCURO = (110, 122, 126)
INTERIOR = (238, 244, 242)
GRADE = (143, 168, 160)
ETIQUETA = (243, 229, 195)
TINTA = (51, 48, 42)
VERDE = (46, 107, 70)
VERMELHO = (179, 57, 46)
LARANJA = (176, 106, 27)
PAPEL = (247, 239, 220)


def fonte(tamanho, mono=False, negrito=False):
    candidatos = (
        ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"]
        if mono and negrito
        else ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]
        if mono
        else ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"]
        if negrito
        else ["/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"]
    )
    for caminho in candidatos:
        if Path(caminho).exists():
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


# (tabela, params, validade, estado, cor da tampa)
POTES = [
    ("pedidos", "[7]", "VENCENDO · 70s", "vencendo", (217, 123, 41)),
    ("estoque", "[5]", "válido · 0s", "fresco", (91, 138, 114)),
    ("clientes", "[1]", "VENCIDO · 100s", "vencido", (179, 57, 46)),
    ("cardapio", "[1]", "VENCIDO · 145s", "vencido", (201, 162, 39)),
]


def desenhar_pote(d, x, base, pote, destaque=False):
    nome, params, validade, estado, cor = pote
    d.rounded_rectangle([x, base - 92, x + 216, base], 10,
                        fill=(255, 255, 255), outline=VERMELHO if estado == "vencido" else (125, 148, 140), width=3)
    d.rounded_rectangle([x + 8, base - 38, x + 208, base - 8], 7, fill=cor + (255,))
    # clareia o conteúdo
    d.rounded_rectangle([x + 8, base - 38, x + 208, base - 8], 7, fill=tuple(min(255, c + 90) for c in cor))
    d.rounded_rectangle([x - 6, base - 108, x + 222, base - 90], 6, fill=cor, outline=(93, 74, 42), width=2)
    d.rectangle([x + 14, base - 82, x + 202, base - 44], fill=ETIQUETA, outline=(201, 176, 120), width=2)
    d.text((x + 24, base - 78), f"{nome} {params}", font=fonte(19, mono=True, negrito=True), fill=TINTA)
    cor_val = VERDE if estado == "fresco" else LARANJA if estado == "vencendo" else VERMELHO
    d.text((x + 24, base - 54), validade, font=fonte(16, mono=True, negrito=True), fill=cor_val)
    if estado == "vencido":
        d.ellipse([x + 196, base - 122, x + 232, base - 86], fill=VERMELHO, outline=(253, 250, 242), width=3)
        d.text((x + 207, base - 114), "!", font=fonte(22, negrito=True), fill=(253, 250, 242))
    if destaque:
        d.rectangle([x - 10, base - 116, x + 226, base + 8], outline=(51, 86, 110), width=3)


def cena(potes_visiveis=4, placar_linhas=8, destaque=-1, visor="3,0°C · hit rate 28,6%"):
    img = Image.new("RGB", (1200, 800), AZULEJO)
    d = ImageDraw.Draw(img)
    for x in range(0, 1200, 60):
        d.line([x, 0, x, 720], fill=LINHA_AZULEJO, width=2)
    for y in range(0, 720, 60):
        d.line([0, y, 1200, y], fill=LINHA_AZULEJO, width=2)
    d.rectangle([0, 720, 1200, 800], fill=(138, 122, 99))
    d.text((600, 26), "ARA 783 · Cache de Consultas", font=fonte(34, negrito=True),
           fill=TINTA, anchor="ma")
    d.text((600, 68), "a geladeira do restaurante — reaproveitar sem dado velho",
           font=fonte(20), fill=(76, 91, 78), anchor="ma")

    # geladeira
    d.rounded_rectangle([60, 118, 700, 712], 18, fill=INOX, outline=INOX_ESCURO, width=4)
    d.rectangle([84, 138, 330, 172], fill=(232, 237, 239), outline=(125, 139, 144), width=2)
    d.text((96, 144), "ARA·783 INOX", font=fonte(20, mono=True, negrito=True), fill=(70, 84, 90))
    d.rounded_rectangle([420, 138, 676, 172], 6, fill=(34, 48, 42), outline=INOX_ESCURO, width=2)
    d.text((432, 146), visor, font=fonte(17, mono=True), fill=(159, 232, 180))
    d.rounded_rectangle([84, 188, 676, 648], 10, fill=INTERIOR, outline=(157, 179, 172), width=3)
    d.rounded_rectangle([300, 188, 460, 202], 6, fill=(255, 246, 207), outline=(216, 201, 138))
    # termômetro
    d.rounded_rectangle([638, 226, 656, 392], 9, fill=(253, 250, 242), outline=INOX_ESCURO, width=2)
    d.rectangle([643, 306, 651, 386], fill=(61, 126, 166))
    d.ellipse([634, 384, 660, 410], fill=(61, 126, 166), outline=INOX_ESCURO, width=2)
    d.text((647, 200), "3°C", font=fonte(17, mono=True), fill=(51, 86, 110), anchor="ma")
    # prateleiras e potes
    for linha in range(2):
        base = 404 + linha * 208
        for x in range(96, 664, 32):
            d.line([x, base - 18, x, base], fill=(195, 212, 205), width=4)
        d.rectangle([84, base, 676, base + 8], fill=GRADE)
    for i, pote in enumerate(POTES[:potes_visiveis]):
        x = 116 + (i % 2) * 268
        base = 404 + (i // 2) * 208
        desenhar_pote(d, x, base, pote, destaque=(i == destaque))
    if potes_visiveis == 0:
        d.text((380, 380), "geladeira vazia — rodando o turno…", font=fonte(22),
               fill=(107, 125, 114), anchor="ma")
    for x in (130, 470):
        d.rounded_rectangle([x, 664, x + 170, 682], 9, fill=(139, 152, 157), outline=INOX_ESCURO, width=2)

    # prancheta
    d.rounded_rectangle([736, 150, 1148, 690], 8, fill=PAPEL, outline=(166, 141, 95), width=3)
    for y in range(230, 680, 36):
        d.line([752, y, 1132, y], fill=(226, 211, 172), width=2)
    d.rounded_rectangle([886, 130, 998, 166], 9, fill=(138, 122, 99), outline=(93, 79, 56), width=3)
    d.text((942, 182), "Prancheta do turno", font=fonte(26, negrito=True), fill=TINTA, anchor="ma")
    linhas = [
        ("consultas: 14 em 200s", TINTA),
        ("hits frescos: 3", VERDE),
        ("stale servido: 1", LARANJA),
        ("misses: 10", VERMELHO),
        ("hit rate: 28,6%", (51, 86, 110)),
        ("invalidações: 3 · LRU: 2", TINTA),
        ("sem cache: 677 ms", TINTA),
        ("economia: 201 ms (29,7%)", VERDE),
    ]
    for i, (texto, cor) in enumerate(linhas[:placar_linhas]):
        d.text((764, 238 + i * 36), texto, font=fonte(21, mono=True), fill=cor)
    d.text((60, 742), "pote etiquetado, validade respeitada — escrita numa tabela joga fora os potes dela",
           font=fonte(20), fill=(247, 239, 220))
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    cena().save(ASSETS / "print.png")
    quadros = [
        cena(potes_visiveis=0, placar_linhas=0, visor="3,0°C · hit rate —"),
        cena(potes_visiveis=1, placar_linhas=2),
        cena(potes_visiveis=2, placar_linhas=4),
        cena(potes_visiveis=3, placar_linhas=6),
        cena(potes_visiveis=4, placar_linhas=8),
        cena(potes_visiveis=4, placar_linhas=8, destaque=1),
        cena(potes_visiveis=4, placar_linhas=8, destaque=2),
        cena(potes_visiveis=4, placar_linhas=8),
    ]
    quadros[0].save(ASSETS / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=900, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
