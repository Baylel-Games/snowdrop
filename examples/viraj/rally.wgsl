fn floor_colour(p:vec2<f32>)->vec3<f32>{return g.bg.rgb;}
// Only opaque body texels carry material 220..223. Resolve each dent in
// its panel's projected tangent frame, independent of camera or time.
fn wreck(p:vec2<f32>, paint:vec3<f32>, slot:u32)->vec3<f32>{
 let base=100u+slot*3u;
 let pose=g.blink[base];
 let damage=g.blink[base+1u];
 let view=g.blink[base+2u];
 let delta=(p-pose.xy)/view.x;
 let xy=vec2<f32>(delta.x,delta.y+delta.x*view.y);
 var result=paint;
 for(var i=0u;i<4u;i++){
   let amount=damage[i];
   if(amount<=0.){continue;}
   let end=i<2u;
   var n=select(vec2<f32>(pose.w,-pose.z),pose.zw,end);
   if((i&1u)!=0u){n=-n;}
   // The far door is hidden by the cabin. At grazing angles a crushed
   // bumper still leaves a scar along the leading/trailing edge.
   if(n.y < -0.26){continue;}
   let reach=select(28.,62.,end)-amount*select(4.,9.,end)*abs(n.x);
   let centre=vec2<f32>(n.x*reach,n.y*reach*view.z-17.);
   let tangent=normalize(vec2<f32>(n.y,-n.x*view.z));
   let d=xy-centre;
   let tex=floor(vec2<f32>(dot(d,tangent),dot(d,vec2<f32>(-tangent.y,tangent.x)))*0.5);
   let grain=hash2(vec2<i32>(tex));
   let shear=sin(tex.x*0.52)*0.85;
   let r=length(vec2<f32>(tex.x/select(2.4,1.65,end),tex.y+shear))+grain*2.;
   let size=1.6+sqrt(amount)*9.;
   let weight=smoothstep(-0.26,0.12,n.y);
   if(r < size+2.) {
     let fold=tex.y+0.20*tex.x+shear;
     let score=abs(fold+sin(tex.x*0.21)*1.6+grain);
     let lip=vec3<f32>(190.,199.,211.);
     let steel=mix(vec3<f32>(22.,21.,32.),vec3<f32>(103.,104.,116.),grain*grain);
     var metal=paint*(0.66+0.24*grain);
     if(r<size && (score<0.92+amount*2.7 || grain<amount*0.32)){
       metal=select(steel,lip,score<0.52 || (r>size-1.6 && grain>0.42));
     }
     if(r<size*0.67 && amount>0.37 && score>0.7){
       metal=select(vec3<f32>(17.,15.,23.),steel,grain>0.56);
       if(abs(fold+3.0)<0.6 && grain>0.24){metal=mix(lip,paint,0.42);}
     }
     result=mix(result,metal,weight);
   }
   if(amount>0.48 && n.y>0.24){
     let glass=xy-vec2<f32>(n.x*34.,n.y*34.*view.z-32.);
     let cell=floor(glass*0.5);
     let radius=length(cell);
     if(radius<amount*7. && paint.b>paint.r && paint.r<135.){
       let spoke=sin(atan2(cell.y,cell.x)*3.5+radius*0.12);
       if(abs(spoke)*radius<0.52 || radius<1.2){
         result=mix(result,vec3<f32>(190.,213.,233.),0.86);
       }
     }
   }
 }
 return result;
}
// Project the road into the local frame of each car. Ground lighting
// stays on the road while the light sources follow pitch and suspension.
fn night_stage(p:vec2<f32>,albedo:vec3<f32>,vehicle:bool,height:u32)->vec3<f32>{
 let cfg=g.blink[96];
 let radius=length(p/g.view.xy-0.5);
 let moon=vec3<f32>(0.104,0.182,0.336);
 let luma=dot(albedo,vec3<f32>(0.24,0.6,0.16));
 let cool=mix(albedo,vec3<f32>(luma),0.54)*moon+vec3<f32>(2.,6.,15.);
 var out=select(cool,albedo*vec3<f32>(0.52,0.61,0.77)+vec3<f32>(1.,2.,5.),vehicle);
 var light_sum=vec3<f32>(0.);
 var emit=vec3<f32>(0.);
 for(var j=0u;j<u32(cfg.x);j++){
   let k=80u+4u*j;
   let car=g.blink[k];
   let extent=g.blink[k+1u];
   let lamp=g.blink[k+2u];
   let wear=g.blink[k+3u];
   let half_spacing=g.blink[112u+j].x;
   let axis=car.zw;
   let side=vec2<f32>(-axis.y,axis.x);
   let body=(p-car.xy)/cfg.y;
   let map=(p-vec2<f32>(car.x,extent.z))/vec2<f32>(cfg.y,cfg.z*cfg.y);
   let forward=dot(map,axis);
   let crossroad=dot(map,side);
   let dist=forward-extent.x;
   let reach=lamp.x;
   let white=mix(vec3<f32>(1.14,0.94,0.65),vec3<f32>(0.92,1.,1.06),lamp.w);
   let brightness=lamp.y*(1.-0.42*wear.x);
   if(dist> -24. && dist<reach && abs(crossroad)<330.){
     let t=max(0.,dist);
     let high=reach>510.;
     let w=11.+t*select(0.59,0.335,high);
     let along=1.-smoothstep(0.31,1.,t/reach);
     let wash=smoothstep(-24.,32.,dist)*(1.-smoothstep(0.,w*1.58+28.,abs(crossroad)));
     var beam=0.;
     for(var s=-1.;s<=1.;s+=2.){
       let radial=abs(crossroad-s*(half_spacing+t*0.086));
       beam+=(1.-smoothstep(0.18,1.,radial/w))*smoothstep(-5.,31.,dist);
     }
     let hot=(0.7*min(beam,1.54)+wash*0.5)*along*brightness;
     let cutoff=select(1.,0.48,height>56u && !vehicle);
     light_sum+=white*hot*cutoff;
     if(!vehicle){
       emit+=white*(wash*along*19.+beam*along*8.)*brightness;
       emit+=white*hot*17.*smoothstep(163.,220.,luma);
     }
   }
   // Short red reflection on loose gravel, brighter under braking and in rain.
   let behind=-forward-extent.y;
   if(behind> -8. && behind<103. && abs(crossroad)<65. && !vehicle){
     let spot=vec2<f32>((abs(crossroad)-21.)/33.,(behind-9.)/(52.+cfg.w*28.));
     emit+=vec3<f32>(43.,3.,1.)*max(0.,1.-length(spot))*(0.64+lamp.z+cfg.w*0.33);
   }
   if(abs(body.x)>126. || abs(body.y)>118.){continue;}
   // Pixel-sized lens highlights and softer halos. Skip the far lamp
   // at grazing angles so light never shines through the opposite door.
   for(var s=-1.;s<=1.;s+=2.){
     for(var end=-1.;end<=1.;end+=2.){
       let head=end>0.;
       let face=axis.y*end;
       let visible=smoothstep(-0.42,0.05,face)*smoothstep(-0.6,0.1,face+axis.x*s*0.58);
       let mount=axis*select(-extent.y,extent.x,head)+side*s*select(g.blink[112u+j].y,half_spacing,head);
       let z=select(wear.z,wear.w,head);
       let d=body-vec2<f32>(mount.x,mount.y*cfg.z-z-mount.x*extent.w);
       let d2=dot(d,d);
       // Confine the bright core to actual paint. A soft reflection
       // can reach the ground but cannot form a floating white disc.
       let lens=select(0.,1.-smoothstep(1.,10.,d2),vehicle);
       let halo=max(0.,1.-d2/select(375.,690.,head));
       let flare=halo*halo/(1.+d2*0.019);
       let tail=vec3<f32>(245.,18.,4.)*(0.73+lamp.z*0.65)*(1.-wear.y*0.46);
       emit+=select(tail,white*237.*brightness,head)*(lens+flare*select(0.13,0.42,vehicle))*visible;
       if(head){emit+=white*max(0.,1.-d2/1240.)*brightness*8.*visible;}
     }
   }
 }
 let pit=g.blink[98];
 if(pit.w>0.){
   let rel=(p-pit.xy)/vec2<f32>(220.,140.)/pit.z;
   light_sum+=vec3<f32>(0.87,0.96,0.78)*(1.-smoothstep(0.06,1.,dot(rel,rel)));
 }
 let bounce=select(1.,0.38,vehicle);
 out+=min(light_sum,vec3<f32>(1.19))*(albedo*0.77+vec3<f32>(14.,12.,9.))*bounce;
 let grain=(hash2(vec2<i32>(p*0.5))-0.5)*4.;
 // Roll off overlapping lights on pale gravel, snow and painted crests.
 let lit=out*(1.-radius*radius*0.67)+emit;
 let extra=max(lit-165.,vec3<f32>(0.));
 let mapped=min(lit,vec3<f32>(165.))+extra/(1.+extra/98.);
 return mapped+grain+vec3<f32>(305.,31.,3.)*g.blink[126].x*radius*radius;
}

fn shade(p:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{
 if(g.ground.x>0.5){return colour;}
 // A small HUD heading marker only when scenery covers the cabin.
 // Sample several points to ignore tiny gaps between branches.
 let driver=g.blink[97];
 let d=p-driver.xy;
 if(driver.x>0. && dot(d,d)<18.*18.){
   var hidden=0;
   for(var j=-1;j<=1;j++){
     for(var k=-1;k<=1;k++){
       let probe=info_at(vec2<i32>(driver.xy)+vec2<i32>(j*18,k*12));
       if((probe.g & OBJECT)!=0u && probe.r<220u){hidden++;}
     }
   }
   if(hidden>=5){
     let axis=normalize(driver.zw);
     let pixel=floor(d*0.5)*2.+1.;
     let x=dot(pixel,axis);
     let y=abs(dot(pixel,vec2<f32>(axis.y,-axis.x)));
     let tip=max(x+1.84*y-13.,-x-0.45*y-5.);
     if(tip<4.){return select(vec3<f32>(16.,22.,36.),vec3<f32>(255.,194.,61.),tip<0.);}
   }
 }
 let uv=p/g.view.xy-0.5;
 let motion=g.blink[124];
 let rush=smoothstep(10.,34.,motion.z);
 let edge=smoothstep(0.23,0.54,length(uv))*rush;
 var scene=colour;
 let night=g.blink[96].x>0.;
 let damaged=info.r>=220u && info.r<224u;
 if(damaged){scene=wreck(p,colour,info.r-220u);}
 if(damaged || info.r==224u){
   if(night){return night_stage(p,scene,true,info.r);}
   if(damaged){return scene;}
   return colour*vec3<f32>(1.,0.985,0.96)+vec3<f32>(2.,1.,1.);
 }

 // Short directional exposure on passing scenery. Keep the racing line,
 // the vehicle sprite, the route notes and the HUD crisp at all speeds.
 if(edge>0.01 && (info.g & OBJECT)!=0u){
   let span=motion.xy*(edge*0.014);
   var sum=vec3<f32>(0.);
   var count=0.;
   for(var k=1;k<=5;k++){
     let q=vec2<i32>(p+span*(f32(k)*0.2));
     if(is_object(q)){
       sum+=textureLoad(colour_tex,q,0).rgb*255.;
       count+=1.;
     }
   }
   if(count>0.){
     var smear=sum/count;
     if(g.grade_mul.w>0.5){smear=smear*g.grade_mul.rgb+g.grade_add.rgb;}
     scene=mix(scene,smear,0.66*edge);
   }
 }
 if(night){return night_stage(p,scene,false,info.r);}
 let grain=hash2(vec2<i32>(p*0.5))-0.5;
 if(g.ground.w<0.5){
   let luma=dot(scene,vec3<f32>(0.26,0.61,0.13));
   scene=mix(scene,vec3<f32>(luma),0.17)*vec3<f32>(1.06,0.94,0.82)+vec3<f32>(15.,7.,6.);
   let flare=pow(max(0.,0.65-uv.x-uv.y*0.78),2.);
   scene+=vec3<f32>(22.,13.,5.)*flare;
 }
 let edgeLight=g.blink[126].x*dot(uv,uv);
 return scene*(1.04-(0.52+0.2*rush)*dot(uv,uv))+grain*8.+edgeLight*vec3<f32>(300.,38.,0.);
}
