import json, os, sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter
frames, out = sys.argv[1:3]
L = "fr en de es it pt id hi ja ko zh".split()
N = {"room": "Chambre de gamer|Gaming room|Gaming-Zimmer|Cuarto gamer|Stanza da gamer|Quarto gamer|Kamar gamer|गेमिंग रूम|ゲーム部屋|게이밍 룸|电竞房", "beach": "Plage|Beach|Strand|Playa|Spiaggia|Praia|Pantai|समुद्र तट|ビーチ|해변|海滩",
     "space": "Espace|Space|Weltraum|Espacio|Spazio|Espaço|Luar angkasa|अंतरिक्ष|宇宙|우주|太空", "camp": "Camp en forêt|Forest camp|Waldcamp|Campamento en el bosque|Campo nel bosco|Acampamento na floresta|Kemah di hutan|जंगल का शिविर|森のキャンプ|숲속 캠프|森林露营",
     "christmas": "Noël|Christmas|Weihnachten|Navidad|Natale|Natal|Natal|क्रिसमस|クリスマス|크리스마스|圣诞节", "japan": "Jardin japonais|Japanese garden|Japanischer Garten|Jardín japonés|Giardino giapponese|Jardim japonês|Taman Jepang|जापानी बगीचा|日本庭園|일본 정원|日式庭院",
     "race": "Circuit de course|Race track|Rennstrecke|Circuito de carreras|Pista da corsa|Pista de corridas|Sirkuit balap|रेस ट्रैक|サーキット|레이싱 서킷|赛车场", "ocean": "Fond de l'océan|Ocean floor|Meeresgrund|Fondo del océano|Fondo dell'oceano|Fundo do oceano|Dasar laut|समुद्र तल|海の底|바닷속|海底",
     "halloween": "Halloween|Halloween|Halloween|Halloween|Halloween|Halloween|Halloween|हैलोवीन|ハロウィン|핼러윈|万圣节", "pirate": "Bateau pirate|Pirate ship|Piratenschiff|Barco pirata|Nave pirata|Navio pirata|Kapal bajak laut|समुद्री डाकू जहाज़|海賊船|해적선|海盗船",
     "concert": "Scène de concert|Concert stage|Konzertbühne|Escenario de concierto|Palco da concerto|Palco de concerto|Panggung konser|कॉन्सर्ट मंच|ライブステージ|콘서트 무대|演唱会舞台", "candy": "Pays des bonbons|Candy land|Süßigkeitenland|País de los dulces|Paese dei dolciumi|País dos doces|Negeri permen|मिठाइयों का देश|お菓子の国|사탕 나라|糖果王国",
     "mountain": "Montagne enneigée|Snowy mountain|Verschneiter Berg|Montaña nevada|Montagna innevata|Montanha nevada|Gunung bersalju|बर्फ़ीला पहाड़|雪山|눈 덮인 산|雪山", "city": "Ville la nuit|City at night|Stadt bei Nacht|Ciudad de noche|Città di notte|Cidade à noite|Kota di malam hari|रात का शहर|夜の街|밤의 도시|都市之夜",
     "castle": "Château fort|Castle|Burg|Castillo|Castello|Castelo|Kastil|किला|お城|성|城堡"}
for n in sys.argv[3:] or N:
    d = os.path.join(out, n)
    os.makedirs(d, exist_ok=True)
    for f in ("", "flat-"):
        i = Image.open(os.path.join(frames, f + n + ".png")).convert("RGBA")
        m, k = Image.new("L", i.size, 0), i.width / 1000
        ImageDraw.Draw(m).ellipse((352 * k, 678 * k, 652 * k, 732 * k), fill=60 if f else 118)
        if not f:
            m = m.filter(ImageFilter.GaussianBlur(7))
        s = Image.new("RGBA", i.size, (12, 6, 20, 0))
        s.putalpha(ImageChops.multiply(m, i.getchannel("A")))
        Image.alpha_composite(i, s).save(os.path.join(d, f + "decor.png"), optimize=True)
    with open(os.path.join(d, "extension.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump({"type": "decor", "name": dict(zip(L, N[n].split("|"))), "author": "Klaybou", "version": "1.0"}, f, ensure_ascii=False, indent=1)
    print(n, sum(os.path.getsize(os.path.join(d, x)) for x in os.listdir(d)) >> 10, "Ko")
