import argparse,json,pathlib
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
parser=argparse.ArgumentParser(description="Build offline vector text symbols from licensed variable fonts")
parser.add_argument("--nunito",required=True,type=pathlib.Path)
parser.add_argument("--noto",required=True,type=pathlib.Path)
args=parser.parse_args()
root=pathlib.Path(__file__).resolve().parents[1]
font=instantiateVariableFont(TTFont(args.nunito),{"wght":800},inplace=True)
jp=instantiateVariableFont(TTFont(args.noto),{"wght":550},inplace=True)
extra=[]
def glyph(text,cat,name=None,face=font):
 gs=face.getGlyphSet(); cmap=face.getBestCmap()
 if any(ord(c) not in cmap for c in text):return
 widths=[face["hmtx"][cmap[ord(c)]][0] for c in text]; total=sum(widths); units=face["head"].unitsPerEm
 scale=min(210/total,180/units)
 pen=SVGPathPen(gs);x=(256-total*scale)/2
 for c,w in zip(text,widths):
  gs[cmap[ord(c)]].draw(TransformPen(pen,(scale,0,0,-scale,x,188)))
  x+=w*scale
 path=pen.getCommands()
 if path:extra.append(["6:"+str(name or text),256,256,path,cat,(text+" "+str(name or text)+" "+cat).lower()])
for n in range(0,1001):glyph(str(n),"Numbers")
for chars,cat in [("ABCDEFGHIJKLMNOPQRSTUVWXYZ","Latin"),("abcdefghijklmnopqrstuvwxyz","Latin"),("АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя","Cyrillic"),("ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρστυφχψω","Greek")]:
 for c in chars:glyph(c,cat,face=jp if cat=="Greek" else font)
for chars,cat in [("ぁあぃいぅうぇえぉおかがきぎくぐけげこごさざしじすずせぜそぞただちぢっつづてでとどなにぬねのはばぱひびぴふぶぷへべぺほぼぽまみむめもゃやゅゆょよらりるれろゎわをん","Hiragana"),("ァアィイゥウェエォオカガキギクグケゲコゴサザシジスズセゼソゾタダチヂッツヅテデトドナニヌネノハバパヒビピフブプヘベペホボポマミムメモャヤュユョヨラリルレロヮワヲンヴヵヶー","Katakana"),("一二三四五六七八九十百千万上下左右中大小天地人日月火水木金土山川田森林花草雨雪風空海石光音本文字学学校生先生友家心力手足目口耳男女子年時分今明白黒赤青緑黄東西南北国世界日本中国語書車電気道駅食飲茶米魚鳥犬猫龍王星雲愛平和新古長短高安楽美旅春夏秋冬","Chinese")]:
 for c in dict.fromkeys(chars):glyph(c,cat,face=jp)
for text in ["x64","x86","64","86","ARM","ARM64","32","128","256","512","1024","CPU","GPU","RAM","ROM","SSD","HDD","USB","BIOS","UEFI","EFI","API","SDK","CLI","GUI","HTTP","HTTPS","SSH","VPN","LAN","WAN","DNS","TCP","IP","NAS","RAID","NTFS","FAT32","EXE","DLL","ISO","ZIP","7Z","TAR","GZ","JSON","XML","YAML","SQL","DB","DEV","PROD","TEST","BETA","LTS","ROOT","BIN","SYS","LOG","TEMP","HOME","APP","DATA"]:
 glyph(text,"Technical","tech-"+text)
extra.append(["6:windows-11",256,256,"M24 24H122V122H24ZM134 24H232V122H134ZM24 134H122V232H24ZM134 134H232V232H134Z","OperatingSystems","windows 11 microsoft os операционная система виндовс"])
(root/"assets/extra-icons.json").write_text(json.dumps(extra,ensure_ascii=False),encoding="utf-8")
print("Additional vector glyphs",len(extra))
