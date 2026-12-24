import zlib, struct, math

S = 1024
def lerp(a,b,t): return a+(b-a)*t
def clamp(x,lo=0.0,hi=1.0): return max(lo,min(hi,x))
def smooth(e0,e1,x):
    t=clamp((x-e0)/(e1-e0)); return t*t*(3-2*t)
# rounded rect signed distance (negative inside)
def rrect(x,y,cx,cy,hw,hh,r):
    dx=abs(x-cx)-hw+r; dy=abs(y-cy)-hh+r
    return math.hypot(max(dx,0.0),max(dy,0.0))+min(max(dx,dy),0.0)-r
rows=[]
# colors top->bottom gradient: cyan #7AE0FF -> blue #6CA6FF, slight deeper bottom
top=(0x9b,0xe7,0xff); bot=(0x5a,0x98,0xff)
for y in range(S):
    row=bytearray([0])  # filter byte 0
    ty=y/(S-1)
    for x in range(S):
        tx=x/(S-1)
        # background rounded square with margin
        margin=64.0
        d=rrect(x+0.5,y+0.5,S/2,S/2,S/2-margin,S/2-margin,190.0)
        bg_a=smooth(1.5,-1.5,d)
        # diagonal gradient
        t=clamp(0.55*ty+0.35*tx)
        r=lerp(top[0],bot[0],t); g=lerp(top[1],bot[1],t); b=lerp(top[2],bot[2],t)
        # subtle highlight top
        hi=smooth(0,0.45,1-ty)*0.18
        r=lerp(r,255,hi); g=lerp(g,255,hi); b=lerp(b,255,hi)
        # soft shadow under glyph
        sh=math.exp(-((x-S/2)**2/(2*(260**2)) + (y-(S/2+26))**2/(2*(120**2))))*0.28
        r*= (1-sh); g*=(1-sh); b*=(1-sh)
        # trackpad glyph: rounded rect outline + dot
        cx,cy=S*0.5,S*0.5-18
        hw,hh,rad=230,150,46
        dg=rrect(x+0.5,y+0.5,cx,cy,hw,hh,rad)
        stroke=abs(dg)-18.0
        ga=smooth(2.0,-2.0,stroke)
        # dot
        dd=math.hypot(x+0.5-cx,y+0.5-cy)-30
        da=smooth(2.0,-2.0,dd)
        a=max(ga,da)
        r=lerp(r,255,a); g=lerp(g,255,a); b=lerp(b,255,a)
        # premultiplied not needed; straight alpha
        row += bytes((int(clamp(r/255.0)*255*bg_a), int(clamp(g/255.0)*255*bg_a), int(clamp(b/255.0)*255*bg_a), int(255*bg_a)))
    rows.append(bytes(row))

def chunk(tag,data):
    return struct.pack(">I",len(data))+tag+data+struct.pack(">I",zlib.crc32(tag+data)&0xffffffff)
raw=b"".join(rows)
png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",S,S,8,6,0,0,0))+chunk(b"IDAT",zlib.compress(raw,9))+chunk(b"IEND",b"")
open("/tmp/tw-recon/icon-1024.png","wb").write(png)
print("wrote",len(png))
