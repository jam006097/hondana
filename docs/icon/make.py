import sys
from PIL import Image, ImageDraw, ImageFilter
S=4; N=1024*S
def lerp(a,b,t): return tuple(int(a[i]+(b[i]-a[i])*t) for i in range(3))
def icon():
    img=Image.new('RGBA',(N,N),(0,0,0,0))
    pad=100*S; size=N-2*pad; r=185*S
    # shadow
    sh=Image.new('RGBA',(N,N),(0,0,0,0)); d=ImageDraw.Draw(sh)
    d.rounded_rectangle([pad,pad+14*S,pad+size,pad+size+14*S],r,fill=(0,0,0,90))
    sh=sh.filter(ImageFilter.GaussianBlur(18*S)); img.alpha_composite(sh)
    # gradient body
    grad=Image.new('RGBA',(N,N))
    top=(92,124,250); bot=(64,56,196)
    gd=ImageDraw.Draw(grad)
    for y in range(N):
        gd.line([(0,y),(N,y)],fill=lerp(top,bot,y/N)+(255,))
    mask=Image.new('L',(N,N),0); ImageDraw.Draw(mask).rounded_rectangle([pad,pad,pad+size,pad+size],r,fill=255)
    img.paste(grad,(0,0),mask)
    # glyph
    g=Image.new('RGBA',(N,N),(0,0,0,0)); gd=ImageDraw.Draw(g)
    base=752*S; rr=22*S
    books=[(84,380,255),(104,450,240),(76,350,228)]
    gap=20*S
    lw=88*S; lh=440*S
    total=sum(b[0]*S for b in books)+gap*len(books)+lw+150*S
    x=(N-total)//2
    band=(80,96,226,115)
    for bw,h,a in books:
        bw*=S
        gd.rounded_rectangle([x,base-h*S,x+bw,base],rr,fill=(255,255,255,a))
        gd.rounded_rectangle([x+18*S,base-h*S+54*S,x+bw-18*S,base-h*S+68*S],7*S,fill=band)
        gd.rounded_rectangle([x+18*S,base-70*S,x+bw-18*S,base-56*S],7*S,fill=band)
        x+=bw+gap
    lean=Image.new('RGBA',(N,N),(0,0,0,0)); ld=ImageDraw.Draw(lean)
    lx=x+78*S
    ld.rounded_rectangle([lx,base-lh,lx+lw,base],rr,fill=(255,255,255,215))
    ld.rounded_rectangle([lx+18*S,base-lh+54*S,lx+lw-18*S,base-lh+68*S],7*S,fill=band)
    lean=lean.rotate(17,center=(lx+lw,base),resample=Image.BICUBIC)
    cut=Image.new('L',(N,N),255); ImageDraw.Draw(cut).rectangle([0,base,N,N],fill=0)
    la=lean.split()[3]; from PIL import ImageChops
    lean.putalpha(ImageChops.multiply(la,cut))
    g.alpha_composite(lean)
    # shelf line
    gd2=ImageDraw.Draw(g)
    gd2.rounded_rectangle([250*S,base+22*S,774*S,base+48*S],13*S,fill=(255,255,255,230))
    img.alpha_composite(g)
    return img.resize((1024,1024),Image.LANCZOS)
im=icon()
out=sys.argv[1]
im.save(out+'/icon.png')
for s,name in [(32,'32x32.png'),(128,'128x128.png'),(256,'128x128@2x.png')]:
    im.resize((s,s),Image.LANCZOS).save(out+'/'+name)
im.save(out+'/icon.icns',format='ICNS')
im.save(out+"/icon.ico",sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
im.resize((180,180),Image.LANCZOS).save(out+'/apple-touch-icon.png')
im.resize((64,64),Image.LANCZOS).save(out+'/favicon-64.png')
