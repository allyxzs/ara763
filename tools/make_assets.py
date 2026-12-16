#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): relógio de ponto
antigo com cartões furados; o GIF fura os cartões dia a dia."""
from PIL import Image, ImageDraw, ImageFont
import math
import os

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
# escala da demo: plantonista por dia (1..14)
ESCALA = ["Ana", "Bruno", "Carla", "Diego", "Elisa", "Fábio", "Ana",
          "Bruno", "Carla", "Diego", "Elisa", "Fábio", "Bruno", "Carla"]
PESSOAS = ["Ana", "Bruno", "Carla", "Diego", "Elisa", "Fábio"]
FDS = {6, 7, 13, 14}


def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()


def cena(dias_furados=14):
    img = Image.new("RGB", (W, H), (232, 224, 204))
    d = ImageDraw.Draw(img)
    # relógio de ponto
    cx, cy, raio = 118, 128, 84
    d.ellipse([cx - raio, cy - raio, cx + raio, cy + raio],
              fill=(247, 241, 222), outline=(93, 74, 51), width=12)
    for hora in range(12):
        ang = math.radians(hora * 30 - 90)
        x1, y1 = cx + 62 * math.cos(ang), cy + 62 * math.sin(ang)
        x2, y2 = cx + 72 * math.cos(ang), cy + 72 * math.sin(ang)
        d.line([x1, y1, x2, y2], fill=(74, 59, 40), width=3)
    for angulo, comp, larg in [(305, 42, 7), (60, 60, 5)]:
        ang = math.radians(angulo - 90)
        d.line([cx, cy, cx + comp * math.cos(ang), cy + comp * math.sin(ang)],
               fill=(74, 59, 40), width=larg)
    d.ellipse([cx - 7, cy - 7, cx + 7, cy + 7], fill=(201, 147, 10))
    d.text((cx, cy + raio + 24), "ARA 763", font=fonte(18, True),
           fill=(74, 59, 40), anchor="mm")
    d.text((478, 52), "Plantão Inteligente", font=fonte(30, True),
           fill=(74, 59, 40), anchor="mm")
    d.text((478, 82), "14 dias · 6 pessoas · diferença máx–mín 1 · sem burnout",
           font=fonte(14), fill=(122, 106, 80), anchor="mm")
    # rack de cartões
    d.rounded_rectangle([232, 104, 796, 398], radius=10, fill=(138, 104, 68))
    for i, nome in enumerate(PESSOAS):
        y = 118 + i * 46
        d.rounded_rectangle([246, y, 782, y + 38], radius=4, fill=(247, 241, 222))
        d.text((258, y + 19), nome, font=fonte(14, True), fill=(74, 59, 40), anchor="lm")
        for dia in range(1, 15):
            x = 348 + (dia - 1) * 30
            meu = ESCALA[dia - 1] == nome and dia <= dias_furados
            if meu:
                cor = (201, 147, 10) if dia in FDS else (74, 59, 40)
                d.ellipse([x - 10, y + 9, x + 10, y + 29], fill=cor)
            else:
                d.ellipse([x - 6, y + 13, x + 6, y + 25], fill=(221, 210, 184))
    d.text((410, 432), "furo dourado = fim de semana · descanso respeitado · 127.0.0.1:7630",
           font=fonte(14), fill=(122, 106, 80), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(0, 15, 2)] + [cena(14)] * 2
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=240, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
