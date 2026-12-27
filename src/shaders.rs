// Shader GLSL 3.30. Baris texel 0 = sisi atas dokumen; warna premultiplied alpha.
pub const FS_COPY: &str = r#"#version 330 core

uniform sampler2D uTex; out vec4 o;
void main(){ o = texelFetch(uTex, ivec2(gl_FragCoord.xy), 0); }"#;

pub const FS_DAB: &str = r#"#version 330 core

uniform sampler2DArray uTips; uniform sampler2D uGrain;
uniform float uHard, uGrainAmt, uGrainScale; uniform int uTip; uniform bool uAA;
float dabMask(vec2 d, vec2 doc, float r, float round_, float flip){
  float m;
  vec2 e = vec2(d.x, d.y/max(round_,0.02));
  if(uTip<0){
    float l=length(e);
    float px = l>0.0 ? length(vec2(e.x, e.y/max(round_,0.02)))/l : 1.0;   // koreksi AA untuk elips
    if(!uAA) m = step(l, max(r,0.5));
    else {
      float edge = clamp((r-l)/px+0.5,0.0,1.0);
      if(r<0.7) edge *= clamp(r/0.7,0.0,1.0);
      float x = clamp((l/max(r,0.001)-uHard)/max(1.0-uHard,0.001),0.0,1.0);
      float soft = uHard>0.985 ? 1.0 : (exp(-4.5*x*x)-0.0111)/0.9889;
      m = edge*max(soft,0.0);
    }
  } else {
    vec2 uv = e/max(r,0.5)*0.5+0.5;
    if(flip<0.0) uv.x=1.0-uv.x;
    if(any(lessThan(uv,vec2(0.0)))||any(greaterThan(uv,vec2(1.0)))) m=0.0;
    else m = texture(uTips, vec3(uv,float(uTip))).r;
    if(!uAA) m=step(0.5,m);
  }
  if(uGrainAmt>0.0){
    float g = texture(uGrain, doc/(512.0*uGrainScale)).r;
    float k = clamp((m*1.35 - g*uGrainAmt*1.25)/max(1.0-uGrainAmt*0.6,0.15),0.0,1.0);
    m = min(m, k);
  }
  return m;
}
in vec2 vD; in vec2 vDoc; flat in vec4 vPos; flat in vec4 vShape; flat in vec4 vCol;
out vec4 o;
void main(){
  float m = dabMask(vD, vDoc, vPos.z, vShape.y, vShape.w)*vPos.w;
  if(m<=0.0) discard;
  o = vec4(vCol.rgb*m, m);
}"#;

pub const FS_FILTER: &str = r#"#version 330 core

uniform sampler2D uTex, uOrig, uSel; uniform int uKind; uniform vec4 uP; uniform vec2 uDir; uniform bool uUseSel;
out vec4 o;
vec3 rgb2hsv(vec3 c){ vec4 K=vec4(0.,-1./3.,2./3.,-1.); vec4 p=mix(vec4(c.bg,K.wz),vec4(c.gb,K.xy),step(c.b,c.g));
  vec4 q=mix(vec4(p.xyw,c.r),vec4(c.r,p.yzx),step(p.x,c.r)); float d=q.x-min(q.w,q.y);
  return vec3(abs(q.z+(q.w-q.y)/(6.*d+1e-10)),d/(q.x+1e-10),q.x); }
vec3 hsv2rgb(vec3 c){ vec3 p=abs(fract(c.xxx+vec3(1.,2./3.,1./3.))*6.-3.); return c.z*mix(vec3(1.),clamp(p-1.,0.,1.),c.y); }
void main(){
  ivec2 p=ivec2(gl_FragCoord.xy); vec4 t=texelFetch(uTex,p,0), r=t;
  vec3 c = t.a>0.0? t.rgb/t.a : vec3(0.0);
  if(uKind==0){ vec3 h=rgb2hsv(c); h.x=fract(h.x+uP.x); h.y=clamp(uP.y>0.0? h.y+(1.0-h.y)*uP.y*step(0.004,h.y) : h.y*(1.0+uP.y),0.,1.);
    c=hsv2rgb(h); c = uP.z>0.0? mix(c,vec3(1.0),uP.z) : c*(1.0+uP.z); r=vec4(c*t.a,t.a); }
  else if(uKind==1){ c+=uP.x; float k=uP.y>0.0? 1.0/max(1.0-uP.y,0.01) : 1.0+uP.y; c=clamp((c-0.5)*k+0.5,0.,1.); r=vec4(c*t.a,t.a); }
  else if(uKind==2){ float sg=max(uP.x,0.01); int n=int(ceil(sg*2.6)); vec4 s=t; float w=1.0; ivec2 mx=textureSize(uTex,0)-1;
    for(int i=1;i<=n;i++){ float g=exp(-float(i*i)/(2.0*sg*sg)); ivec2 d=ivec2(uDir)*i;
      s+=(texelFetch(uTex,clamp(p+d,ivec2(0),mx),0)+texelFetch(uTex,clamp(p-d,ivec2(0),mx),0))*g; w+=2.0*g; }
    r=s/w; }
  else if(uKind==3){ vec4 b=texelFetch(uTex,p,0), q=texelFetch(uOrig,p,0); vec3 qc=q.a>0.?q.rgb/q.a:vec3(0.), bc=b.a>0.?b.rgb/b.a:qc;
    r=vec4(clamp(qc+(qc-bc)*uP.y,0.,1.)*q.a,q.a); }
  else if(uKind==4){ r=vec4((1.0-c)*t.a,t.a); }
  else if(uKind==5){ float l=dot(c,vec3(0.299,0.587,0.114)); float a=clamp((uP.x-l)/max(uP.x-uP.y,0.01),0.,1.)*t.a; r=vec4(vec3(0.0),a); }
  else if(uKind==6){ float n=max(uP.x,2.0); c=floor(c*(n-1.0)+0.5)/(n-1.0); r=vec4(c*t.a,t.a); }
  if(uUseSel) r = mix(texelFetch(uOrig,p,0), r, texelFetch(uSel,p,0).r);
  o=r;
}"#;

pub const FS_LAYER: &str = r#"#version 330 core

float lum(vec3 c){ return dot(c, vec3(0.3,0.59,0.11)); }
vec3 clipC(vec3 c){
  float l=lum(c), n=min(c.r,min(c.g,c.b)), x=max(c.r,max(c.g,c.b));
  if(n<0.0) c = l+(c-l)*l/max(l-n,1e-5);
  if(x>1.0) c = l+(c-l)*(1.0-l)/max(x-l,1e-5);
  return c;
}
vec3 setLum(vec3 c,float l){ return clipC(c+(l-lum(c))); }
float sat(vec3 c){ return max(c.r,max(c.g,c.b))-min(c.r,min(c.g,c.b)); }
vec3 setSat(vec3 c,float s){
  float n=min(c.r,min(c.g,c.b)), x=max(c.r,max(c.g,c.b));
  return x>n ? (c-n)*s/(x-n) : vec3(0.0);
}
vec3 burn(vec3 b, vec3 s){ return mix(1.0-min(vec3(1.0),(1.0-b)/max(s,vec3(1e-4))), vec3(1.0), step(vec3(0.9999),b)); }
vec3 dodge(vec3 b, vec3 s){ return mix(min(vec3(1.0), b/max(1.0-s,vec3(1e-4))), vec3(0.0), step(b,vec3(0.0001))); }
vec3 hardL(vec3 b, vec3 s){ return mix(2.0*b*s, 1.0-2.0*(1.0-b)*(1.0-s), step(0.5,s)); }
vec3 softL(vec3 b, vec3 s){
  vec3 d = mix(((16.0*b-12.0)*b+4.0)*b, sqrt(b), step(0.25,b));
  return mix(b-(1.0-2.0*s)*b*(1.0-b), b+(2.0*s-1.0)*(d-b), step(0.5,s));
}
vec3 blendRGB(int m, vec3 b, vec3 s){
  switch(m){
    case 1: return min(b,s);
    case 2: return b*s;
    case 3: return burn(b,s);
    case 4: return max(b+s-1.0,0.0);
    case 5: return max(b-s,0.0);
    case 6: return max(b,s);
    case 7: return b+s-b*s;
    case 8: return dodge(b,s);
    case 10: return min(b+s,1.0);
    case 11: return hardL(s,b);
    case 12: return softL(b,s);
    case 13: return hardL(b,s);
    case 14: return mix(burn(b,2.0*s), dodge(b,2.0*s-1.0), step(0.5,s));
    case 15: return clamp(b+2.0*s-1.0,0.0,1.0);
    case 16: return mix(min(b,2.0*s), max(b,2.0*s-1.0), step(0.5,s));
    case 17: return abs(b-s);
    case 18: return b+s-2.0*b*s;
    case 19: return min(b/max(s,vec3(1e-4)),1.0);
    case 20: return setLum(setSat(s,sat(b)),lum(b));
    case 21: return setLum(setSat(b,sat(s)),lum(b));
    case 22: return setLum(s,lum(b));
    case 23: return setLum(b,lum(s));
  }
  return s;
}
uniform sampler2D uTex, uBack, uMask;
uniform float uOpacity; uniform int uMode; uniform bool uUseMask, uClip;
uniform vec4 uTint;      // rgb + aktif
uniform vec4 uTone;      // aktif, jarak titik (px), sudut, kepadatan(0 = ikuti gambar)
out vec4 o;
void main(){
  ivec2 p = ivec2(gl_FragCoord.xy);
  vec4 s = texelFetch(uTex,p,0);
  if(uTone.x>0.5 && s.a>0.0){
    vec3 c=s.rgb/s.a;
    float dark = uTone.w>0.0 ? uTone.w : 1.0-lum(c);
    dark*=s.a;
    float cs=cos(uTone.z), sn=sin(uTone.z);
    vec2 q=mat2(cs,-sn,sn,cs)*gl_FragCoord.xy/uTone.y;
    vec2 f=abs(fract(q)-0.5);
    float inv = dark>0.5 ? 1.0 : 0.0;
    float area = inv>0.5 ? 1.0-dark : dark;
    if(inv>0.5) f = 0.5-f;
    float r=sqrt(area/3.14159265);
    float a=clamp((r-length(f))*uTone.y+0.5,0.0,1.0);
    if(area<0.004) a=0.0;
    if(inv>0.5) a=1.0-a;
    s=vec4(0.0,0.0,0.0,a);
  }
  if(uTint.a>0.5) s.rgb = (s.rgb*0.0 + mix(uTint.rgb, vec3(1.0), s.a>0.0? lum(s.rgb/s.a):0.0))*s.a;
  if(uUseMask) s *= texelFetch(uMask,p,0).a;
  s *= uOpacity;
  vec4 b = texelFetch(uBack,p,0);
  if(uMode==9){            // glow dodge: sumber premultiplied langsung mencerahkan
    vec3 bc = b.a>0.0? b.rgb/b.a : vec3(0.0);
    vec3 r = min(bc/max(1.0-s.rgb,vec3(1e-4)),1.0);
    float al = uClip? b.a : s.a+b.a-s.a*b.a;
    o = vec4(r*b.a + (uClip? vec3(0.0) : s.rgb*(1.0-b.a)), al);
    return;
  }
  vec3 mixd = s.rgb;
  if(uMode!=0 && s.a>0.0 && b.a>0.0) mixd = mix(s.rgb, s.a*clamp(blendRGB(uMode,b.rgb/b.a,s.rgb/s.a),0.0,1.0), b.a);
  if(uClip){
    vec3 full = (uMode!=0 && s.a>0.0 && b.a>0.0) ? s.a*clamp(blendRGB(uMode,b.rgb/b.a,s.rgb/s.a),0.0,1.0) : s.rgb;
    o = vec4(full*b.a + b.rgb*(1.0-s.a), b.a);
  } else o = vec4(mixd + b.rgb*(1.0-s.a), s.a + b.a*(1.0-s.a));
}"#;

pub const FS_MERGE: &str = r#"#version 330 core

uniform sampler2D uLayer, uStroke, uSel;
uniform float uOpacity; uniform int uMode; uniform bool uUseSel, uLock;
out vec4 o;
void main(){
  ivec2 p=ivec2(gl_FragCoord.xy);
  vec4 l=texelFetch(uLayer,p,0), s=texelFetch(uStroke,p,0)*uOpacity;
  if(uUseSel) s*=texelFetch(uSel,p,0).r;
  if(uMode==1) o = uLock ? l : l*(1.0-s.a);
  else if(uLock) o = vec4(s.rgb*l.a + l.rgb*(1.0-s.a), l.a);
  else o = s + l*(1.0-s.a);
}"#;

pub const FS_MIXDAB: &str = r#"#version 330 core

uniform sampler2DArray uTips; uniform sampler2D uGrain;
uniform float uHard, uGrainAmt, uGrainScale; uniform int uTip; uniform bool uAA;
float dabMask(vec2 d, vec2 doc, float r, float round_, float flip){
  float m;
  vec2 e = vec2(d.x, d.y/max(round_,0.02));
  if(uTip<0){
    float l=length(e);
    float px = l>0.0 ? length(vec2(e.x, e.y/max(round_,0.02)))/l : 1.0;   // koreksi AA untuk elips
    if(!uAA) m = step(l, max(r,0.5));
    else {
      float edge = clamp((r-l)/px+0.5,0.0,1.0);
      if(r<0.7) edge *= clamp(r/0.7,0.0,1.0);
      float x = clamp((l/max(r,0.001)-uHard)/max(1.0-uHard,0.001),0.0,1.0);
      float soft = uHard>0.985 ? 1.0 : (exp(-4.5*x*x)-0.0111)/0.9889;
      m = edge*max(soft,0.0);
    }
  } else {
    vec2 uv = e/max(r,0.5)*0.5+0.5;
    if(flip<0.0) uv.x=1.0-uv.x;
    if(any(lessThan(uv,vec2(0.0)))||any(greaterThan(uv,vec2(1.0)))) m=0.0;
    else m = texture(uTips, vec3(uv,float(uTip))).r;
    if(!uAA) m=step(0.5,m);
  }
  if(uGrainAmt>0.0){
    float g = texture(uGrain, doc/(512.0*uGrainScale)).r;
    float k = clamp((m*1.35 - g*uGrainAmt*1.25)/max(1.0-uGrainAmt*0.6,0.15),0.0,1.0);
    m = min(m, k);
  }
  return m;
}
in vec2 vD; in vec2 vDoc; flat in vec4 vPos; flat in vec4 vShape; flat in vec4 vCol;
uniform sampler2D uSrc, uCarry, uSel;
uniform vec2 uOrg, uDelta, uSize; uniform int uMode, uSlot; uniform float uMix, uDensity;
uniform bool uUseSel, uLock;
out vec4 o;
vec4 src(vec2 doc){ return textureLod(uSrc,(clamp(doc,vec2(0.5),uSize-0.5)-uOrg)/vec2(textureSize(uSrc,0)),0.0); }
void main(){
  float m = dabMask(vD, vDoc, vPos.z, vShape.y, vShape.w)*vPos.w;
  if(uUseSel) m *= texelFetch(uSel,ivec2(gl_FragCoord.xy),0).r;
  vec2 doc = gl_FragCoord.xy;
  vec4 b = src(doc), r;
  if(uMode==0){            // cat bercampur
    vec4 c = texelFetch(uCarry, ivec2(uSlot,0), 0);
    float wa = (1.0-uMix), wc = uMix*c.a;
    float tot = wa+wc;
    vec3 col = tot>1e-4 ? (vCol.rgb*wa + (c.a>1e-4? c.rgb/c.a : vec3(0.0))*wc)/tot : vec3(0.0);
    float a = m*uDensity*mix(1.0, tot, uMix);
    r = vec4(col*a,a) + b*(1.0-a);
  } else if(uMode==1){     // gosok
    r = mix(b, src(doc-uDelta), m);
  } else {                 // blur
    float R = max(vPos.z*0.22,1.0); vec4 s=b*0.2; float w=0.2;
    for(int i=0;i<12;i++){ float a=float(i)*2.39996; float q=sqrt((float(i)+0.5)/12.0); float g=exp(-1.5*q*q);
      s+=src(doc+vec2(cos(a),sin(a))*q*R)*g; w+=g; }
    r = mix(b, s/w, m);
  }
  if(uLock) r = vec4(r.a>1e-4 ? r.rgb/r.a*b.a : b.rgb, b.a);
  o = r;
}"#;

pub const FS_OVER: &str = r#"#version 330 core

uniform sampler2D uBase, uTop; out vec4 o;
void main(){ ivec2 p=ivec2(gl_FragCoord.xy); vec4 t=texelFetch(uTop,p,0); o=t+texelFetch(uBase,p,0)*(1.0-t.a); }"#;

pub const FS_PICKUP: &str = r#"#version 330 core

uniform sampler2D uWork; uniform vec2 uC, uSize; uniform float uR; out vec4 o;
void main(){
  vec4 s=vec4(0.0);
  for(int i=0;i<16;i++){ float a=float(i)*2.39996; float q=sqrt((float(i)+0.5)/16.0)*uR*0.65;
    s+=texelFetch(uWork, ivec2(clamp(uC+vec2(cos(a),sin(a))*q, vec2(0.0), uSize-1.0)),0); }
  o = s/16.0;
}"#;

pub const FS_SELMUL: &str = r#"#version 330 core

uniform sampler2D uTex, uSel; uniform bool uInvert; out vec4 o;
void main(){ ivec2 p=ivec2(gl_FragCoord.xy); float s=texelFetch(uSel,p,0).r; o=texelFetch(uTex,p,0)*(uInvert?1.0-s:s); }"#;

pub const FS_THUMB: &str = r#"#version 330 core

uniform sampler2D uTex; uniform vec4 uRect; uniform vec2 uOut; uniform int uKind; out vec4 o;
void main(){
  vec2 cell=uRect.zw/uOut, a=uRect.xy+floor(gl_FragCoord.xy)*cell; vec4 s=vec4(0.0); ivec2 mx=textureSize(uTex,0)-1;
  for(int y=0;y<6;y++) for(int x=0;x<6;x++) s+=texelFetch(uTex, clamp(ivec2(a+(vec2(x,y)+0.5)/6.0*cell),ivec2(0),mx),0);
  s/=36.0; if(uKind==1) s=vec4(vec3(s.a),1.0); o=s;
}"#;

pub const FS_TINTMASK: &str = r#"#version 330 core

uniform sampler2D uTex; uniform vec4 uColor; out vec4 o;
void main(){ float m=texelFetch(uTex,ivec2(gl_FragCoord.xy),0).r*uColor.a; o=vec4(uColor.rgb*m,m); }"#;

pub const FS_VIEW: &str = r#"#version 330 core

uniform sampler2D uComp, uSel; uniform mat3 uInv; uniform vec2 uDoc; uniform vec3 uBg; uniform bool uUseSel, uNearest;
uniform float uTime, uGrid, uPx; uniform vec3 uCheckA, uCheckB, uPaper; uniform int uBoard;
out vec4 o;
float selAt(vec2 d){ return texture(uSel, d/uDoc).r; }
void main(){
  vec2 sp = gl_FragCoord.xy;
  vec2 d = (uInv*vec3(sp,1.0)).xy;
  vec2 e = min(d, uDoc-d);
  float inside = clamp(min(e.x,e.y)/uPx+0.5,0.0,1.0);
  vec3 bg = uBg;
  if(inside<=0.0){ o=vec4(bg,1.0); return; }
  vec4 c = uNearest ? texelFetch(uComp, clamp(ivec2(floor(d)),ivec2(0),ivec2(uDoc)-1),0) : texture(uComp, d/uDoc, -0.5);
  vec2 ck=floor(sp/9.0); vec3 chk = mod(ck.x+ck.y,2.0)<0.5? uCheckA : uCheckB;
  if(uBoard>=0){ // papan tulis: motif berada di bawah tinta
    chk=uPaper; vec3 ink = dot(uPaper,vec3(0.3,0.6,0.1))>0.5 ? vec3(0.0):vec3(1.0); vec2 g=abs(fract(d/60.0-0.5)-0.5)*60.0/uPx; float l=0.0;
    if(uBoard==1) l=1.0-clamp(min(g.x,g.y),0.0,1.0); else if(uBoard==2) l=(1.0-clamp(length(g)-1.2,0.0,1.0))*2.2; else if(uBoard==3) l=1.0-clamp(g.y,0.0,1.0);
    chk=mix(chk,ink,l*0.13);
  }
  vec3 col = c.rgb + chk*(1.0-c.a);
  if(uGrid>0.0){
    vec2 g=abs(fract(d/uGrid-0.5)-0.5)*uGrid/uPx; float l=1.0-clamp(min(g.x,g.y),0.0,1.0);
    col=mix(col,vec3(0.25,0.5,0.85),l*0.45);
  }
  if(uUseSel){
    mat2 J=mat2(uInv); vec2 dx=J*vec2(1.0,0.0), dy=J*vec2(0.0,1.0);
    float s=step(0.5,selAt(d)), n=step(0.5,selAt(d+dx)), k=step(0.5,selAt(d+dy)), q=step(0.5,selAt(d-dx)), w=step(0.5,selAt(d-dy));
    vec2 edge = min(d,uDoc-d); bool border = s>0.5 && min(edge.x,edge.y)<uPx;
    if((s>0.5 && (n<0.5||k<0.5||q<0.5||w<0.5)) || border) col = mod(sp.x+sp.y-uTime*14.0,10.0)<5.0? vec3(0.05):vec3(1.0);
  }
  o=vec4(mix(bg,col,inside),1.0);
}"#;

pub const FS_WARP: &str = r#"#version 330 core

uniform sampler2D uTex; uniform mat3 uInv; uniform vec2 uSrcSize; uniform bool uNearest;
out vec4 o;
void main(){
  vec3 q = uInv*vec3(gl_FragCoord.xy,1.0);
  if(q.z<=0.0){ o=vec4(0.0); return; }
  vec2 s=q.xy/q.z;
  if(uNearest){
    ivec2 i=ivec2(floor(s));
    o = (any(lessThan(i,ivec2(0)))||any(greaterThanEqual(i,ivec2(uSrcSize)))) ? vec4(0.0) : texelFetch(uTex,i,0); return;
  }
  vec2 e = clamp(min(s,uSrcSize-s)+0.5,0.0,1.0);
  o = texture(uTex, s/uSrcSize, -0.35)*e.x*e.y;
}"#;

pub const VS_DAB: &str = r#"#version 330 core

layout(location=0) in vec4 aPos;    // x, y, radius, alpha
layout(location=1) in vec4 aShape;  // sudut, kebulatan, seed, balik
layout(location=2) in vec4 aColor;
uniform vec2 uSize;
out vec2 vD; out vec2 vDoc; flat out vec4 vPos; flat out vec4 vShape; flat out vec4 vCol;
void main(){
  vec2 c = vec2(gl_VertexID&1, gl_VertexID>>1)*2.0-1.0;
  float pad = aPos.z + 1.5;
  vec2 d = c*pad;
  float cs=cos(aShape.x), sn=sin(aShape.x);
  vec2 w = aPos.xy + mat2(cs,sn,-sn,cs)*d;
  vD=d; vDoc=w; vPos=aPos; vShape=aShape; vCol=aColor;
  gl_Position = vec4(w/uSize*2.0-1.0,0.0,1.0);
}"#;

pub const VS_FULL: &str = r#"#version 330 core

out vec2 vUv;
void main(){
  vec2 p = vec2((gl_VertexID<<1)&2, gl_VertexID&2);
  vUv = p; gl_Position = vec4(p*2.0-1.0, 0.0, 1.0);
}"#;

pub const BLEND_MODES: [(&str, &str); 24] = [
    ("normal", "Normal"),
    ("darken", "Gelapkan"),
    ("multiply", "Multiply"),
    ("color-burn", "Color burn"),
    ("linear-burn", "Linear burn"),
    ("subtract", "Kurangi"),
    ("lighten", "Terangkan"),
    ("screen", "Screen"),
    ("color-dodge", "Color dodge"),
    ("glow-dodge", "Glow dodge"),
    ("add", "Tambah"),
    ("overlay", "Overlay"),
    ("soft-light", "Soft light"),
    ("hard-light", "Hard light"),
    ("vivid-light", "Vivid light"),
    ("linear-light", "Linear light"),
    ("pin-light", "Pin light"),
    ("difference", "Difference"),
    ("exclusion", "Exclusion"),
    ("divide", "Bagi"),
    ("hue", "Hue"),
    ("saturation", "Saturasi"),
    ("color", "Warna"),
    ("luminosity", "Luminositas"),
];

pub fn source(name: &str) -> (&'static str, &'static str) {
    let fs = match name {
        "LAYER" => FS_LAYER, "COPY" => FS_COPY, "MERGE" => FS_MERGE, "DAB" => return (VS_DAB, FS_DAB), "MIXDAB" => return (VS_DAB, FS_MIXDAB),
        "PICKUP" => FS_PICKUP, "WARP" => FS_WARP, "OVER" => FS_OVER, "SELMUL" => FS_SELMUL, "FILTER" => FS_FILTER, "VIEW" => FS_VIEW,
        "THUMB" => FS_THUMB, "TINTMASK" => FS_TINTMASK, _ => unreachable!("shader {name}"),
    };
    (VS_FULL, fs)
}
// Perekam: gambar layar jadi NV12 dalam satu tekstur satu kanal.
pub const VS_NV12: &str = "#version 330 core\nvoid main(){ vec2 p=vec2((gl_VertexID<<1)&2, gl_VertexID&2); gl_Position=vec4(p*2.0-1.0,0.0,1.0); }";
/// Baris 0 sasaran = baris teratas gambar. BT.709 rentang terbatas, urutan UV sesuai NV12.
pub const FS_NV12: &str = r#"#version 330 core
uniform sampler2D uRgb; uniform ivec2 uSize; out vec4 o;
vec3 at(int x,int y){ return texelFetch(uRgb, ivec2(min(x,uSize.x-1), uSize.y-1-min(y,uSize.y-1)), 0).rgb; }
const vec3 K=vec3(0.2126,0.7152,0.0722);
void main(){
  ivec2 p=ivec2(gl_FragCoord.xy); float v;
  if(p.y<uSize.y) v=(16.0+219.0*dot(at(p.x,p.y),K))/255.0;
  else { int x=p.x/2*2, y=(p.y-uSize.y)*2; vec3 c=(at(x,y)+at(x+1,y)+at(x,y+1)+at(x+1,y+1))*0.25; float l=dot(c,K); v=(128.0+224.0*((p.x&1)==0 ? (c.b-l)/1.8556 : (c.r-l)/1.5748))/255.0; }
  o=vec4(v,0.0,0.0,1.0);
}"#;
pub fn blend_index(mode: &str) -> i32 { BLEND_MODES.iter().position(|m| m.0 == mode).unwrap_or(0) as i32 }
