#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1571 (PIL only, offline)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#4ade80"; ACCENT2 = "#2dd4bf"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750
    img=Image.new("RGB",(W,H),(10,15,22)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(10+8*y//H,15+10*y//H,22+14*y//H))
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(55,))
    d.ellipse([820,420,1360,900],fill=hx(ACCENT2)+(45,))
    d.rounded_rectangle([48,36,620,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),"ARA 1571 · Environmental Complaint Builder",font=font(25,True),fill=(240,247,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(11,18,32) if i==0 else (220,235,250))
    d.text((52,118),"Riverbank evidence map",font=font(30,True),fill=(240,250,255))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    hero="river"
    if hero=="paw":
        d.ellipse([255,400,495,580],fill=hx(ACCENT))
        for (x,y) in [(215,300),(315,240),(435,240),(535,300)]:
            d.ellipse([x-52,y-70,x+52,y+70],fill=hx(ACCENT2))
    elif hero=="river":
        pts=[(80,560),(230,450),(360,540),(500,400),(660,300)]
        d.line(pts,fill=hx(ACCENT),width=20,joint="curve")
        pts2=[(x,y+70) for x,y in pts]; d.line(pts2,fill=hx(ACCENT2),width=10,joint="curve")
        for x,y in pts[1:]:
            r=18+int(5*t); d.ellipse([x-r,y-r,x+r,y+r],fill=hx(ACCENT2),outline=(255,255,255),width=3)
    elif hero=="territory":
        d.polygon([(140,600),(210,300),(380,220),(560,300),(620,500),(460,640),(240,650)],outline=hx(ACCENT),width=8)
        d.polygon([(220,580),(300,380),(450,330),(540,470),(420,600)],fill=hx(ACCENT)+(60,))
        d.line([(180,620),(330,500),(470,420),(580,300)],fill=hx(ACCENT2),width=9)
        for x,y in [(300,520),(440,440),(540,350)]:
            d.ellipse([x-16,y-16,x+16,y+16],fill=hx(ACCENT2),outline=(255,255,255),width=3)
    elif hero=="rings":
        for r,col in [(200,ACCENT),(150,ACCENT2),(100,ACCENT)]:
            d.ellipse([375-r,435-r,375+r,435+r],outline=hx(col),width=18)
        d.ellipse([340,400,410,470],fill=hx(ACCENT2))
    elif hero=="folder":
        for i,lab in enumerate(["ID","RES","WORK","FAM"]):
            x=100+i*140
            d.rounded_rectangle([x,230,x+125,290],18,fill=hx(ACCENT) if i==0 else (255,255,255,35))
            d.text((x+18,248),lab,font=font(22,True),fill=(11,18,32) if i==0 else (230,240,250))
        d.rounded_rectangle([100,285,650,640],26,fill=(255,255,255,14),outline=hx(ACCENT),width=4)
        d.rounded_rectangle([140,330,320,500],18,fill=hx(ACCENT)+(200,))
        for i,wd in enumerate([230,180,205]):
            d.rounded_rectangle([360,345+i*62,360+wd,345+i*62+24],12,fill=hx(ACCENT2) if i==0 else (255,255,255,110))
    else:  # harbor
        d.polygon([(560,230),(625,230),(608,520),(578,520)],fill=(255,255,255,40),outline=hx(ACCENT),width=4)
        d.rounded_rectangle([545,195,640,232],12,fill=hx(ACCENT2))
        d.polygon([(545,214),(240,300),(240,400)],fill=hx(ACCENT2)+(45,))
        for row,col in [(560,ACCENT),(620,ACCENT2)]:
            pts=[(80+i*8,row+18*math.sin(i/6+t*6)) for i in range(72)]
            d.line(pts,fill=hx(col),width=9)
        for x,y in [(200,420),(350,370),(480,440)]:
            d.ellipse([x-15,y-15,x+15,y+15],fill=hx(ACCENT),outline=(255,255,255),width=3)
    cards=[("RECORDS","6"),("READINESS","42%"),("URGENT OPEN","4")]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132
        d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+48),val,font=font(38,True),fill=(255,255,255))
    d.rounded_rectangle([732,576,1152,690],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((762,594),"AVG LEVEL",font=font(19,True),fill=hx(ACCENT))
    d.text((762,624),"3.83 / 5",font=font(38,True),fill=(255,255,255))
    # animated progress bar (demo.gif motion)
    d.rounded_rectangle([48,706,1152,724],9,fill=(255,255,255,30))
    d.rounded_rectangle([48,706,48+1104*t,724],9,fill=hx(ACCENT))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
