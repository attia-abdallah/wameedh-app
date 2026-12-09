import uharfbuzz as hb, sys
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
def shape(path,text,feats=None,direction=None):
    blob=hb.Blob.from_file_path(path); face=hb.Face(blob); font=hb.Font(face)
    buf=hb.Buffer(); buf.add_str(text); buf.guess_segment_properties()
    if direction: buf.direction=direction
    hb.shape(font,buf,feats or {})
    return buf.glyph_infos,buf.glyph_positions,face.upem
def outline(path,text,size,track=None,extra=None):
    """returns (svgpath, width, bbox) at cap height scale; size = units->px factor"""
    tt=TTFont(path); gs=tt.getGlyphSet(); order=tt.getGlyphOrder()
    infos,pos,upem=shape(path,text)
    s=size/upem; x=0; pen=SVGPathPen(gs); bp=BoundsPen(gs)
    for i,(inf,p) in enumerate(zip(infos,pos)):
        name=order[inf.codepoint]
        dx=(extra[i] if extra else 0)
        t=(s,0,0,-s,(x+p.x_offset)*s+dx*s,-p.y_offset*s)
        gs[name].draw(TransformPen(pen,t)); gs[name].draw(TransformPen(bp,t))
        x+=p.x_advance+dx+(track or 0)
    return pen.getCommands(),x*s,bp.bounds
