
from PIL import Image, ImageDraw, ImageFont
import math, os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#34d399"; ACC2="#a7f3d0"; BG="#04150f"; KIND="spiro"; TITLE="ARA 1127 · Breathing Diary"; BIG="7.4 /10"
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def font(s):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def hero(d,cx,cy,t=0.0):
    if KIND=="circle":
        r=95+35*math.sin(t*math.pi*2)
        for rr,col in [(r+38,hx(ACC)),(r,hx(ACC2)),(r*0.55,(236,254,255))]:
            d.ellipse([cx-rr,cy-rr,cx+rr,cy+rr],fill=col)
    elif KIND=="waves":
        for k,col in enumerate([hx(ACC),hx(ACC2),(147,197,253)]):
            pts=[(cx-190+x,cy-70+k*62+28*math.sin((x/55)+t*6+k)) for x in range(0,381,8)]
            d.line(pts,fill=col,width=13,joint="curve")
    elif KIND=="spiro":
        hs=[70,115,92,150,128,180,160]
        for i,h in enumerate(hs):
            hh=h*(0.82+0.18*math.sin(t*6+i))
            d.rounded_rectangle([cx-190+i*56,cy+105-hh,cx-152+i*56,cy+105],12,fill=hx(ACC) if i%2 else hx(ACC2))
    else:
        dy=22*math.sin(t*math.pi*2)
        d.ellipse([cx-95,cy-130+dy,cx+95,cy+95+dy],fill=hx(ACC))
        d.ellipse([cx-58,cy-105+dy,cx-5,cy-35+dy],fill=(255,255,255))
        d.line([cx,cy+95+dy,cx-14,cy+160+dy],fill=hx(ACC2),width=4)
def frame(w,h,t=0.0):
    im=Image.new("RGB",(w,h),hx(BG)); d=ImageDraw.Draw(im,"RGBA")
    d.ellipse([-220,-260,420,300],fill=hx(ACC)+(46,)); d.ellipse([w-380,-200,w+180,320],fill=hx(ACC2)+(36,))
    d.rounded_rectangle([36,30,330,72],21,outline=hx(ACC),width=2); d.text((56,41),"LOCAL · 127.0.0.1",font=font(19),fill=hx(ACC2))
    d.text((36,92),TITLE,font=font(40),fill=(241,245,249))
    for i,(x,y) in enumerate([(36,180),(660,180),(36,500),(660,500)]):
        if w>700: d.rounded_rectangle([x,y,x+500,y+285],24,fill=(255,255,255,18),outline=(255,255,255,48),width=1)
    hero(d,286 if w>700 else w//2,322 if w>700 else h//2,t)
    if w>700:
        d.text((700,215),BIG,font=font(64),fill=hx(ACC)); d.text((700,300),"EN · PT · ES",font=font(28),fill=(226,232,240))
        for i in range(4): d.rounded_rectangle([700,360+i*24,700+260-i*38,374+i*24],7,fill=hx(ACC) if i%2==0 else hx(ACC2))
        d.text((70,545),"EN  PT  ES",font=font(30),fill=(226,232,240))
        d.text((700,545),"demo · api · grafico.svg",font=font(25),fill=(148,163,184))
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1200,800).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(720,450,i/18) for i in range(18)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
print("assets ok")
