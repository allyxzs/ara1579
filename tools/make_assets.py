#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (fictional demo data)."""
from PIL import Image, ImageDraw, ImageFont
import os
ACC="#34d399"; MOTIF="return"; NAME="ARA 1579 — E-commerce Rights Checker"
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def motif(d,x,y,s,acc):
    if MOTIF=="ramp":
        d.polygon([(x,y+s),(x+s,y+s),(x+s,y)],fill=acc)
        for i in range(4): d.rectangle([x+10+i*s//5,y+s-(i+1)*s//5,x+10+i*s//5+s//7,y+s],fill=(255,255,255))
    elif MOTIF=="dialogue":
        d.rounded_rectangle([x,y+20,x+s*0.62,y+s*0.62],28,fill=acc); d.rounded_rectangle([x+s*0.38,y+s*0.45,x+s,y+s*0.9],28,fill=(240,240,245))
    elif MOTIF=="tag":
        d.polygon([(x+30,y),(x+s-10,y),(x+s,y+s*0.55),(x+s*0.5,y+s),(x,y+s*0.55)],fill=acc); d.ellipse([x+38,y+22,x+62,y+46],fill=(11,15,23))
    elif MOTIF=="return":
        d.arc([x,y,x+s,y+s],40,340,fill=acc,width=16); d.polygon([(x+6,y+18),(x+52,y+6),(x+34,y+54)],fill=acc)
    elif MOTIF=="cancel":
        d.ellipse([x,y,x+s,y+s],fill=acc); d.line([x+s*0.32,y+s*0.32,x+s*0.68,y+s*0.68],fill=(255,255,255),width=16); d.line([x+s*0.68,y+s*0.32,x+s*0.32,y+s*0.68],fill=(255,255,255),width=16)
    else:
        for i in range(5): d.rounded_rectangle([x+i*(s//5),y+s-(i+1)*s//5,x+i*(s//5)+s//7,y+s],8,fill=acc)
def frame(w,h,t):
    img=Image.new("RGB",(w,h),(11,15,23)); d=ImageDraw.Draw(img); acc=hx(ACC)
    d.ellipse([-w//4,-h//2,w//2,h//2],fill=tuple(c//3 for c in acc))
    d.text((48,42),NAME,font=font(34 if w>900 else 24),fill=(255,255,255))
    d.text((48,92),"The return arrow has a deadline — count it before it closes."[:86],font=font(19 if w>900 else 14),fill=(185,196,214))
    motif(d,60,170,240 if w>900 else 150,acc)
    for i in range(4):
        bx=380+i*180 if w>900 else 280+i*120; by=190 if w>900 else 160
        d.rounded_rectangle([bx,by,bx+150,by+120],18,fill=(28,36,52),outline=acc)
        d.rectangle([bx+16,by+86,bx+16+int(118*min(1,t*(i+1)/3)),by+100],fill=acc)
    d.rounded_rectangle([48,h-92,w-48,h-48],16,fill=(28,36,52))
    d.rectangle([64,h-76,64+int((w-128)*t),h-64],fill=acc)
    return img
os.makedirs("assets",exist_ok=True)
frame(1200,675,1).save("assets/print.png")
frames=[frame(800,450,(i+1)/12) for i in range(12)]
frames[0].save("assets/demo.gif",save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets/print.png assets/demo.gif")
