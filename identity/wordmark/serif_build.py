import sys,re,os,cairosvg; sys.path.insert(0,'/tmp/brand/scripts')
from serif_wm import *
OUT=sys.argv[1]; os.makedirs(OUT,exist_ok=True)
mark=re.search(r'd="([^"]+)"',open('/tmp/brand/mark-clean.svg').read()).group(1)
CAP=100; EMB=1.6
dl,wl,bl=outline('/tmp/fonts/Tinos-400.ttf','WAMEEDH',CAP/0.66015625,track=-80)
da,wa,ba=outline('/tmp/fonts/Amiri-400.ttf','وميض',150)
# latin bbox
lx0,ly0,lx1,ly1=bl; ax0,ay0,ax1,ay1=ba
def P(d,c): return f'<path d="{d}" fill="{c}" stroke="{c}" stroke-width="{EMB}" stroke-linejoin="miter"/>'
def M(x,y,h,c): w=h*408/621; return f'<svg x="{x:.2f}" y="{y:.2f}" width="{w:.2f}" height="{h:.2f}" viewBox="171 66 408 621"><path fill="{c}" d="{mark}"/></svg>',w
pad=EMB
files={}
cols={'ondark':'#E5ECF5','onlight':'#0B1422','white':'#FFFFFF','black':'#000000'}
for k,c in cols.items():
    # latin alone
    files[f'wordmark-latin-{k}']=(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{lx0-pad:.2f} {ly0-pad:.2f} {lx1-lx0+2*pad:.2f} {ly1-ly0+2*pad:.2f}">{P(dl,c)}</svg>',lx1-lx0)
    files[f'wordmark-arabic-{k}']=(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{ax0-pad:.2f} {ay0-pad:.2f} {ax1-ax0+2*pad:.2f} {ay1-ay0+2*pad:.2f}">{P(da,c)}</svg>',ax1-ax0)
    # horizontal lockup: mark height 1.6 cap, centred on cap
    mh=160; mtop=-50-mh/2; m,mw=M(0,mtop,mh,c); gap=mw*0.5
    W=mw+gap+(lx1-lx0)
    files[f'lockup-horizontal-{k}']=(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {mtop:.2f} {W+pad:.2f} {mh:.2f}">{m}<g transform="translate({mw+gap-lx0:.2f},0)">{P(dl,c)}</g></svg>',W)
    # arabic lockup: name left, mark on the right; arabic body centred on mark centre
    k2=0.8; aw2=(ax1-ax0)*k2; acy=((ay0+ay1)/2-6)*k2
    m2,_=M(aw2+gap+4,mtop,mh,c)
    files[f'lockup-arabic-{k}']=(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {mtop:.2f} {aw2+gap+mw+8:.2f} {mh:.2f}"><g transform="translate({-ax0*k2+4:.2f},{-50-acy:.2f}) scale({k2})">{P(da,c)}</g>{m2}</svg>',0)
    # bilingual: mark left, WAMEEDH over وميض (arabic scaled to latin width*0.5?)
    s=0.78; ah=(ay1-ay0)*s; th=100+34+ah; mh3=th*1.0; m3,mw3=M(0,-100,mh3,c); g3=mw3*0.45
    files[f'lockup-bilingual-{k}']=(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -100 {mw3+g3+lx1-lx0+pad:.2f} {mh3:.2f}">{m3}<g transform="translate({mw3+g3-lx0:.2f},0)">{P(dl,c)}</g><g transform="translate({mw3+g3+(lx1-lx0)-(ax1)*s:.2f},{34-ay0*s:.2f}) scale({s})">{P(da,c)}</g></svg>',0)
for n,(svg,_) in files.items():
    open(f'{OUT}/{n}.svg','w').write(svg)
    cairosvg.svg2png(bytestring=svg.encode(),write_to=f'{OUT}/{n}.png',output_width=1600)
print(len(files),'files')
