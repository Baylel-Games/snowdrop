const fs = require('node:fs'), z = require('node:zlib');
process.chdir(__dirname);
fs.mkdirSync('art/sprites',{recursive:true});
function png(name,w,h,draw) {
  const b = Buffer.alloc((w*4+1)*h), header = Buffer.alloc(13);
  function put(x,y,c,opacity=255) {
    if(x<0||x>=w||y<0||y>=h) return;
    b.writeUInt32BE(c*256+opacity,y*(w*4+1)+x*4+1);
  }
  draw(put);
  const u=n=>{const a=Buffer.alloc(4);a.writeUInt32BE(n);return a};
  function chunk(k,data) {
    const d=Buffer.concat([Buffer.from(k),data]);
    return Buffer.concat([u(data.length),d,u(z.crc32(d))]);
  }
  header.set([...u(w),...u(h),8,6]);
  fs.writeFileSync('art/'+name+'.png', Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',header),chunk('IDAT',z.deflateSync(b)),chunk('IEND',Buffer.alloc(0))]));
}
// Offline flat sprite sheets. The game loads only RGBA and no slices.
const objects=[], sheets=[sprite('dust',12,12,[6,6])]
// Reserve one live frame for each body. Longer directions are streamed from the sheets.
png('sprites/cars',170*8,136*4,()=>{})
let bodies=sprite('cars',170,136,[85,90])
bodies.anims.loop={frames:8,dirs:4,row:0}
sheets.push(bodies)
for(const name of ['classics','groupb','modern','millennium']){
 const portraits=sprite(name,724,362,[362,181])
 portraits.anims.loop={frames:2,dirs:3,row:0}
 sheets.push(portraits)
}
// Each wide portrait spans two adjacent 627 px cells.
const legends=sprite('legends',627,627,[314,314])
legends.anims.loop={frames:2,dirs:2,row:0}
sheets.push(legends)
const cards=sprite('cards',174,87,[87,87])
cards.anims.loop={frames:13,dirs:2,row:0}
sheets.push(cards)
const wheel=sprite('wheel',32,32,[16,16])
wheel.anims.loop={frames:64,dirs:128,row:0}
sheets.push(wheel)
const road=sprite('road',160,160)
// The visible window uses a 4x4 rolling texture cache, independent of stage length.
road.anims.loop={frames:4,dirs:4,row:0}
png('sprites/road',640,640,()=>{})
sheets.push(road,sprite('paddock',640,360))
// Pack the tall tire sheet alongside the first portrait bank.
const order=['cards','dust','wheel','classics','modern','groupb','road','millennium','legends','cars','paddock']
sheets.sort((a,b)=>order.indexOf(a.id)-order.indexOf(b.id))
let seed=3319
const rnd=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
function scenery(id,w,h,count,shadow,draw,detail){
 const fan=id.startsWith('fan'), wide=id==='wall'||id==='tape'||id==='broken'
 const dirs=id==='service'?16:wide?16:fan||id.startsWith('banner')?8:id==='tower'?4:1
 const frames=fan?3:1
 const fw=Math.ceil(Math.hypot(w,h))+4, pivot=Math.ceil(count*.84+fw*.3)+1, fh=pivot+Math.ceil(fw*.3)+1
 const sheet=sprite(id,fw,fh,[Math.floor(fw/2),pivot])
 sheet.shadow=fan?3:wide||id.startsWith('banner')||id==='fallen'?0:Math.max(2,Math.floor(w*.31))
 sheet.height=count
 sheet.anims.loop={frames,dirs,row:0,fps:13,loop:true}
 sheets.push(sheet)
 const dots=[]
 const dot=(x,y,k,c)=>dots.push([Math.round(x),Math.round(y),Math.round(k),c])
 function box(x,y,k,a,b,d,c){
  for(let i=0;i<a;i++)for(let j=0;j<b;j++)for(let l=0;l<d;l++)dot(x+i,y+j,k+l,c)
 }
 draw(dot,box)
 png('sprites/'+id,fw*frames,fh*dirs,put=>{
  for(let f=0;f<frames;f++)for(let dir=0;dir<dirs;dir++){
   const yaw=dir*2*Math.PI/dirs, sn=Math.sin(yaw),cs=Math.cos(yaw)
   const depth=new Float32Array(fw*fh).fill(-999)
   for(let [x,y,z,c] of dots){
    if(f){
      const swing=(f===1?1:-1)*Math.sign(y+.5)
      if(z<10){ x+=swing*(10-z)*.53; if(swing<0)z+=Math.max(0,4-z*.4) }
      if(z>=11&&Math.abs(y)>=4){x-=swing*3;z-=Math.max(0,z-17)*.65}
      if(z>10)x+=(z-10)*.13
    }
    const u=x*cs-y*sn, v=x*sn+y*cs, d=v*.8165+z*.57735
    const a=sheet.pivot[0]+Math.round(u),b=pivot+Math.round(v*.57735-z*.8165)
    for(let i=0;i<2;i++)for(let j=0;j<2;j++){
      const n=(b+j)*fw+a+i
      const lift=d-(i+j)*1.3
      if(a+i>=0&&a+i<fw&&b+j>=0&&b+j<fh&&depth[n]<lift){
        depth[n]=lift
        const dye=detail ? detail(c,a+i-sheet.pivot[0],b+j-pivot,cs,sn) : c
        put(f*fw+a+i,dir*fh+b+j,tone(dye,i+j?.84:1))
      }
    }
   }
  }
 })
}
const ink=0x14182a,trim=0x343448,sky=0x85d4e3,blue=0x124cef,white=0xfffae7,
 red=0xf02b24,gold=0xffb926,black=0x090d1c
function tone(c,m){return [16,8,0].reduce((v,k)=>v+(Math.min(255,Math.round(((c>>k)&255)*m))<<k),0)}

for(let t=0;t<3;t++)scenery('pine'+t,64,64,80,24,(p,b)=>{
 const bark=0x604438
 b(-3,-3,0,6,6,55,bark)
 for(let j=0;j<7;j++){
  const r=28-j*3
  for(let x=-r;x<=r;x++)for(let y=-r;y<=r;y++){
    const a=Math.atan2(y,x),l=Math.hypot(x,y)
    const flare=2*Math.sin(7*a+j)+1.4*Math.cos(12*a)+rnd()*2
    if(l>r+flare)continue
    let h=Math.floor((1-l/r)*(24-j)+flare*.68)
    let k=15+j*7+Math.max(0,h)
    let m=(.76+.18*Math.cos(6*a)+rnd()*.18+j*.047-(x+y)*.006)
    let c=tone([0x57603c,0x777643,0x384939][t],m)
    b(x,y,k-5,1,1,6,tone(c,.56));p(x,y,k,c)
    if(rnd()<.16)p(x,y,k+1,tone(c,1.3))
  }
 }
})
scenery('stone',38,36,23,3,(p,b)=>{
 for(let x=-18;x<=18;x++)for(let y=-17;y<=17;y++){
  let h=18-Math.max(Math.abs(x*.97),Math.abs(y)*1.3,Math.abs(x+y)*.74)+x*.19
  if(h<0)continue
  let c=tone(x-y>12?0x99847b:x+y>6?0xbea58a:0xebd2a4,.91+rnd()*.12)
  b(x,y,0,1,1,h,tone(c,.7));p(x,y,h,c)
 }
})
for(let t=0;t<2;t++)scenery('brush'+t,26,26,16,2,(p,b)=>{
 for(let i=0;i<140;i++){
   let x=Math.floor(rnd()*18)-9,y=Math.floor(rnd()*18)-9,h=rnd()*8+5-Math.hypot(x,y)*.55
   b(x,y,0,1,1,h,tone(t?0xd39445:0x968143,.58+rnd()*.64))
   if(i%7===0)b(x,y,h,2,2,2,t?0xffe381:0xff7846)
 }
})
scenery('wall',24,8,11,2,(p,b)=>{
 b(-12,-4,0,24,8,4,0x654741)
 b(-12,-3,3,24,6,7,white);b(-12,-3,3,12,6,7,red)
})
scenery('post',6,6,14,2,(p,b)=>{
 b(-2,-2,0,4,4,13,white);b(-2,-2,8,4,4,4,ink);b(-2,-2,9,4,4,2,gold)
})
// Reflective black/yellow hazard posts on both sides of each bump zone.
scenery('hazard',10,10,23,2,(p,b)=>{
 b(-2,-2,0,4,4,22,ink)
 for(let z=4;z<22;z++) b(-2,-2,z,4,4,1,z===21?white:z%6<3?gold:ink)
 b(-3,-3,19,6,6,2,gold)
})
scenery('flag',24,8,54,1,(p,b)=>{
 b(-2,-2,0,4,4,53,ink)
 for(let k=12;k<53;k++){
   let y=Math.round(Math.sin(k*.23))
   b(0,y,k,11,2,1,k>44||k<17?white:red)
   if(k%8<3)b(2,y-1,k,7,4,1,white)
 }
})
scenery('tower',18,18,53,4,(p,b)=>{
 b(-8,-8,0,16,16,53,red)
 for(let k=0;k<4;k++)for(let i=0;i<4;i++){
   b(-8,-8+4*i,15+4*k,16,4,4,(i+k)%2?white:ink)
   b(-8+4*i,-8,15+4*k,4,16,4,(i+k)%2?white:ink)
 }
 b(-8,-8,46,16,16,4,white);b(-7,-7,52,14,14,1,ink)
})
// Spectators face local +X. Camera straps, jackets, caps, raised arms.
const jackets=[0x243b59,0x71412e,0xd94729,0xf5c265,0x222033,0x48677a,
  0xe9d2ab,0x404d49,0x9a3324,0x182338,0x35718f,0x692235]
jackets.forEach((coat,i)=>scenery('fan'+i,20,20,30,1,(p,b)=>{
 const skin=[0xc68056,0xefaf78,0x9a5d40][i%3], pants=[0x322733,0x42546a,0x342d2a,0x5c4645][i%4]
 const lens=i%4===0
 for(let side of [-1,1]){
    let y=side*2-1
    b(-1,y,0,4,2,2,ink)
    b(-1,y,2,3,2,8,pants)
 }
 b(-2,-3,9,5,6,3,tone(coat,.6))
 b(-2,-3,12,5,6,6,coat)
 b(-1,-3,17,4,6,2,tone(coat,1.22))
 b(3,0,11,1,1,6,tone(coat,.65))
 b(-1,-1,18,3,3,2,skin)
 b(-1,-2,20,4,4,4,skin)
 b(-2,-2,20,2,4,4,0x332732)
 b(-2,-2,23,5,4,2,i%2?0x362524:ink)
 if(i%3!==1){
    const cap=[red,ink,white,gold][i%4]
    b(-2,-2,24,5,4,2,cap);b(2,-2,24,3,4,1,cap)
 }
 for(let side of [-1,1]){
    const wave=!lens && (i%3===0 || (i%2 && side===1))
    for(let n=0;n<9;n++){
       const x=lens?Math.min(n,4):wave?1+n*.35:1+n*.25
       const y=side*(lens?4-n*.27:wave?4+n*.45:4)
       const z=lens?16+n*.74:wave?17+n:17-n*.86
       b(Math.round(x)-1,Math.round(y)-1,Math.round(z),2,2,2,n>6?skin:coat)
    }
 }
 if(lens){
   b(3,-2,20,3,5,4,ink);b(6,-1,21,3,3,2,black);b(8,0,22,1,1,1,sky)
 }
}))
scenery('tape',24,6,17,2,(p,b)=>{
 b(-12,-1,0,2,2,16,0x623923)
 b(-12,-1,15,2,2,1,white)
 for(let x=-12;x<12;x++)
   b(x,0,12-Math.round(Math.cos(x*.13)*2),1,1,2,(x+12)%8<4?red:white)
})
// All five designs use the same fabric, folds, pole and eight camera angles.
const emblem=[
 '   ####      ',
 '  ##      #  ',
 ' ##       #  ',
 ' ##     #####',
 ' ##      ### ',
 '  ##    #   #',
 '   ####      ',
]
for(let i=0;i<5;i++)scenery('banner'+i,24,8,50,1,(p,b)=>{
 const colours=[[0x16865b,white,red],[blue,white,red],[ink,red,gold],[blue,white,blue],[red,red,red]][i]
 b(-10,-1,0,2,2,47,ink)
 for(let x=0;x<19;x++)for(let z=0;z<12;z++){
   const j=i<2?Math.floor(x*3/19):2-Math.floor(z/4)
   const k=Math.round(Math.sin(x*.45)*1.5)
   b(x-9,k-1,z+34+Math.round(Math.cos(x*.35)),1,2,1,tone(colours[j],.91+.1*k))
 }
},i!==4?null:(c,u,v,cs,sn)=>{
 // Apply the fine detail after rasterization so folds don't erase the star.
 if(c===ink || Math.abs(cs)<.1)return c
 const x=(u-.5)/cs
 const row=Math.round(v+32-.58*x*sn)+3
 return emblem[row]?.[Math.round(x+6)]==='#' ? white : c
})
scenery('broken',24,8,10,1,(p,b)=>{
 b(-12,-3,0,24,6,3,trim);b(-12,-2,3,10,5,4,0xa83c2e);b(1,-2,3,11,5,3,0xa38160)
 for(let x=-10;x<=9;x+=3)b(x,0,5,2,4,2,ink)
})
scenery('fallen',24,12,4,1,(p,b)=>{
 for(let x=-11;x<12;x++)b(x,Math.sin(x*.45)*2,0,1,3,2,x%8<3?red:white)
 b(-8,1,0,15,2,2,0x76513b)
})
scenery('leaf',20,18,4,1,(p,b)=>{
 for(let i=0;i<43;i++)b(rnd()*16-8,rnd()*12-6,0,2,1,2,i%2?0x594532:0x9f792f)
})
// A rounded chassis footprint in the same isometric projection as the axles.
png('sprites/shade',80*16,56*10,put=>{
 for(let n=0;n<160;n++){
   const yaw=n*Math.PI/160,s=Math.sin(yaw),c=Math.cos(yaw)
   for(let j=0;j<56;j++)for(let i=0;i<80;i++){
     const x=i-39.5,y=(j-27.5)/Math.sqrt(1/3)
     const u=Math.abs(x*c+y*s),v=Math.abs(y*c-x*s)
     const d=Math.hypot(Math.max(0,u-24),Math.max(0,v-7))
     if(d<9)put(80*(n%16)+i,56*Math.floor(n/16)+j,d<7?0x36212c:0x593534)
   }
 }
})
const shade=sprite('shade',80,56,[40,28])
shade.anims.loop={frames:16,dirs:10,row:0}
sheets.push(shade)
png('sprites/garage-shadow',64,10,put=>{
 for(let x=0;x<64;x++)for(let y=0;y<10;y++){
 if(Math.abs(y-5+(x-32)*.098)<3.5&&x>3&&x<62)put(x,y,0x542a2a)
 }
})
sheets.push(sprite('garage-shadow',64,10,[32,5]))
png('sprites/footprint',128,8,put=>{
 for(let x=0;x<128;x++)for(let y=0;y<8;y++){
  const d=((x-63.5)/64)**2+((y-3.5)/4)**2
  if(d<.78||d<1&&(x+y)%2)put(x,y,d<.56?0x311f25:0x552c29)
 }
})
sheets.push(sprite('footprint',128,8,[64,4]))
png('sprites/scrape',24,12,put=>{
 for(let x=0;x<24;x++)for(let y=0;y<12;y++){
   const k=y+Math.round(1.7*Math.sin(x*.65)+.18*(x-12))
   if(Math.abs(x-12)*.28+Math.abs(k-6)<3+rnd()*3)put(x,y,k===4||k===8?0xb1a190:k===3?0xffebbc:k<6?0x392730:0x151625)
 }
})
sheets.push(sprite('scrape',24,12,[12,6]))
fs.writeFileSync('art/objects.json',JSON.stringify({refs:[],background:[8,14,26],objects}))
// Short glint from a spectator camera.
png('sprites/glint',19,19,p=>{
 for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++){
   const r=Math.hypot(x,y)
   if(!x||!y||r<3.1||(Math.abs(x)===Math.abs(y)&&r<5))
     p(9+x,9+y,r<3.1?0xffffff:r<6?0xfff6d4:0xffdd9c)
 }
})
sheets.push(sprite('glint',19,19,[9,9]))
png('sprites/dust',12,12,p=>{for(let x=0;x<12;x++)for(let y=0;y<12;y++)if(Math.hypot(x-6,y-6)<4+rnd()*2)p(x,y,white)})

// Separate snow-laden branch tiers and volcanic spires for the endurance roads.
for(let t=0;t<2;t++)scenery('pineSnow'+t,58,58,79,20,(p,b)=>{
 b(-2,-2,0,5,5,58,0x514050)
 for(let j=0;j<7;j++){
  const r=25-j*3
  for(let x=-r;x<=r;x++)for(let y=-r;y<=r;y++){
    const a=Math.atan2(y,x),d=Math.hypot(x,y)/r, ridge=Math.cos(8*a+j)
    if(d>0.88+ridge*.14+rnd()*.16)continue
    const h=Math.round(14+j*8+(1-d)*17+ridge*2)
    const m=Math.min(1.05,.84-(x+y)*.008+rnd()*.1)
    b(x,y,h-5,1,1,5,tone(t?0x204058:0x345769,m))
    if(d<.58+.45*rnd()+ridge*.2) b(x,y,h,1,1,2,tone(t?0xcbdfe7:0xf4fcff,m))
  }
 }
})
scenery('stoneSpire',38,38,77,13,(p,b)=>{
 for(let z=0;z<76;z++){
  const cap=z>61, r=cap?11-(z-62)*.68:16-z*.178
  for(let i=0;i<94;i++){
    const a=i/94*Math.PI*2,l=r+Math.sin(7*a+.02*z)*1.25+rnd()*.64
    const c=cap?0x894637:z%19<4?0xc17852:0xfac18e
    p(l*Math.cos(a)+z*.04,l*Math.sin(a),z,tone(c,.81-Math.cos(a)*.21-Math.sin(a)*.13+rnd()*.08))
  }
 }
})
function sprite(id,frameW,frameH,pivot=[0,0]){
 return {id,file:'sprites/'+id+'.png',frameW,frameH,pivot,additive:false,glow:false,anims:{loop:{frames:1,row:0,loop:true}}}
}

// Detached bumper, lamp lens and safety glass. One grid unit per texel.
const parts = {
  bumper: ['   ssssss  ', ' sswwwwwws ', 'rwwwwwwwwsk','krrrrrrrkk ', ' kkkkkkk   '],
  lens: ['  sws ', ' srraa','krrrak',' krrk ', '  kk  '],
  glass: ['   w','  wb',' wbb',' bbs',' bs '],
}
const colours = {k:0x151723,s:0x556176,w:0xfff7df,r:0xcd2531,a:0xff9a27,b:0x99deff}
for(const [id,rows] of Object.entries(parts)){
 const w=rows[0].length,h=rows.length
 png('sprites/'+id,w,h,p=>rows.forEach((row,y)=>[...row].forEach((c,x)=>{
   if(c!==' ')p(x,y,colours[c])
 })))
 sheets.push(sprite(id,w,h,[w>>1,h>>1]))
}
// Feathered, scalloped dust. Keep the opaque 12 px gravel sheet separate:
// sparks, pebbles and impact fragments still need their hard pixel edges.
png('sprites/plume',64,64,put=>{
 const lobes=[[0,0,25],[-12,6,16],[11,-6,19],[4,12,16],[-6,-15,14],[-16,-9,11],[17,9,13]]
 const hash=(x,y)=>{const a=Math.sin(x*134.5+y*47.7)*43758.5;return a-Math.floor(a)}
 function noise(x,y){
   const i=Math.floor(x),j=Math.floor(y),u=x-i,v=y-j
   return (1-v)*(hash(i,j)*(1-u)+hash(i+1,j)*u)+v*(hash(i,j+1)*(1-u)+hash(i+1,j+1)*u)
 }
 for(let y=0;y<64;y++)for(let x=0;x<64;x++){
   const u=x-31.5,v=y-31.5
   const n=.53*noise(x/9,y/9)+.32*noise(x/4,y/4)+.15*hash(x,y)
   let air=1
   for(const [a,b,r] of lobes){
     const f=Math.max(0,1-Math.hypot(u-a,v-b)/r)
     air*=1-f*f*(3-2*f)
   }
   const ink=Math.round(212+42*n-14*v/32)
   put(x,y,Math.min(255,ink)*0x10101,Math.min(255,Math.round((1-air)*(.43+n)*244)))
 }
})
sheets.push(sprite('plume',64,64,[32,32]))
// Handheld lamps share the frame and heading of the raised right hand.
// A cool lens is steady. Warm flames bend through six silhouettes above a fixed wick.
for (const fire of [false,true]) {
 const id=fire?'torch':'lantern', n=fire?6:1
 png('sprites/'+id,64*n,64,p=>{
  for(let f=0;f<n;f++){
   const lean=[0,1,1,0,-1,-1][f], top=[9,10,12,11,10,9][f]
   for(let y=-32;y<32;y++)for(let x=-32;x<32;x++){
    let u=x+32+64*f,v=y+32
    const radius=Math.hypot(x,y+(fire?6:2))
    const falloff=Math.max(0,1-radius/(fire?25:19))
    if(falloff>0)p(u,v,fire?0xff5517:0x9ccfff,Math.round((fire?144:104)*falloff**2))
    if(fire){
      if(Math.abs(x)<1.2 && y<=0 && y>=-4)p(u,v,0xff7831,184)
      const h=-y-3, d=Math.abs(x-lean*h*.21-Math.sin(h*.83+f*1.047)*.67)
      if(h>=0 && h<top && d<2.8-h*1.93/top)p(u,v,h<4 && d<1.53?0xfff9c2:h<7?0xffb52b:0xfc5223)
      if(y===-15-f%3 && x===lean*3)p(u,v,0xff9a38,165)
    }else{
      if(Math.abs(x)<=2 && y<=0 && y>=-5)p(u,v,Math.abs(x)==2?0x61b7eb:0xfffbe6)
      if((x==0&&Math.abs(y+3)<8)||(y==-3&&Math.abs(x)<7))p(u,v,0xe4f6ff,radius>3?121:255)
    }
   }
  }
 })
 const light=sprite(id,64,64,[32,32])
 light.anims.loop.frames=n;light.additive=true;light.glow=true;sheets.push(light)
}
// Service canopy, compressor, trolley drawers and stacked rally wheels.
scenery('service',62,46,43,9,(p,b)=>{
 const teal=0x00b8af,light=0x52e8c9,deep=0x006a79,metal=0xaac7c8
 b(-27,-17,0,55,35,1,trim)
 b(-27,-17,1,55,2,1,teal)
 for(const x of [-25,25])for(const y of [-15,15]){
   b(x,y,0,1,1,29,metal); b(x-1,y-1,0,3,3,3,ink)
 }
 b(-24,15,2,49,1,22,deep)
 for(const x of [-22,10]){
   b(x,3,1,13,9,13,ink)
   for(let z=3;z<13;z+=3){b(x,2,z,12,1,2,red);b(x+2,1,z+1,8,1,1,metal)}
   b(x-1,1,14,15,11,1,white)
 }
 for(const x of [-18,-8,17]){
   for(let z=2;z<=(x===-18?16:10);z++)
    for(let i=-5;i<=5;i++)for(let j=-5;j<=5;j++){
      const r=i*i+j*j
      if(r<=24&&r>=5)p(x+i,j-10,z,z%5===1?black:z%5===3&&j<0?trim:ink)
    }
 }
 for(let y=-18;y<=18;y++)for(let x=-28;x<=28;x++){
   const h=Math.round(Math.min(18-Math.abs(y),28-Math.abs(x))*.66)
   const stripe=Math.abs(x)>19&&Math.abs(x)<24
   p(x,y,28+h,stripe?white:y>0?deep:Math.abs(x)>22?teal:light)
 }
 for(const y of [-18,18]){
  b(-28,y,24,57,1,4,deep); b(-28,y,23,57,1,1,white)
  for(const x of [-25,19])b(x,y,24,7,1,4,teal)
 }
})
// Use the spare height in the row occupied by the wheel animations.
sheets.splice(sheets.indexOf(wheel)+1,0,sheets.pop())
const pit=sprite('pitboard',24,34,[12,33])
pit.height=32;pit.shadow=3;sheets.push(pit)
png('sprites/pitboard',24,34,p=>{
 const box=(x,y,w,h,c)=>{for(let i=x;i<x+w;i++)for(let j=y;j<y+h;j++)p(i,j,c)}
 box(10,18,4,16,ink);box(11,19,1,14,white)
 box(1,1,22,22,ink);box(2,2,20,20,white);box(3,3,18,18,0x007e89)
 for(const [i,row] of ['11110','11001','11001','11110','11000','11000','11000'].entries())
  for(let j=0;j<5;j++)if(row[j]==='1')box(7+j*2,5+i*2,2,2,white)
})
fs.writeFileSync('art/sprites/sprites.json',JSON.stringify({sheets}))
// App icon generated on the same pixel grid as the title lettering.
png('icon',1024,1024,put=>{
 for(let x=0;x<1024;x++)for(let y=0;y<1024;y++){
  const u=x/16,v=y/16
  if(Math.hypot(Math.max(0,Math.abs(u-32)-16),Math.max(0,Math.abs(v-32)-16))>12)continue
  let c=0x141b30
  const k=u+v*.32
  if(k<34)c=red
  if(k>47&&k<52)c=gold
  if(k>54&&k<59)c=red
  const j=Math.floor((v-15)/5),i=Math.floor((k-21)/5)
  if(j>=0&&j<7&&i>=0&&i<7&&([28,54,99,99,127,99,99][j]&(64>>i)))c=white
  put(x,y,c)
 }
})
