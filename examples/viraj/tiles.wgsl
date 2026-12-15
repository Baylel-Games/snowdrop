fn paddock(p:vec2<f32>)->vec3<f32>{
 let n=hash2(vec2<i32>(p));
 let x=p.x;let y=p.y;
 let dark=vec3<f32>(17.,23.,36.);
 if(y>=238.){
   let tile=floor((x-15.)/102.);
   let local=x-15.-tile*102.;
   if(tile<0.||tile>5.||local>97.||y<245.||y>319.){return dark;}
   return vec3<f32>(36.,46.,63.)+0.20*(320.-y)+n*3.;
 }
 if(x>417.-y*0.19){
   return dark+vec3<f32>(8.,9.,13.)*floor((x+y*0.19)/60.)*0.12+n*2.;
 }
 // Screen-printed foothills and spectators, with a bright opening
 // behind the car. A separate palette distinguishes both collections.
 var sky=mix(vec3<f32>(231.,176.,125.),vec3<f32>(255.,225.,171.),y/176.);
 if(distance(p,vec2<f32>(337.,67.))<35.){sky=vec3<f32>(255.,232.,182.);}
 let high=abs(x-195.)/205.;
 for(var layer=0;layer<3;layer++){
   let l=f32(layer);
   let h=121.+l*18.-high*32.+vnoise(vec2<f32>(x,l*129.),24.)*22.;
   if(y>h){sky=mix(vec3<f32>(210.,139.,96.),vec3<f32>(115.,68.,56.),0.44*l);}
 }
 for(var layer=0;layer<3;layer++){
   let l=f32(layer);
   let u=x/(5.+2.*l)+l*4.8;
   let r=hash2(vec2<i32>(i32(u),layer));
   let head=187.-high*62.+r*13.+l*11.;
   let dx=abs(fract(u)-0.5);
   let dy=(y-head)/(5.+l);
   if((length(vec2<f32>(dx,dy*0.52))<0.31 || (dy>0.5+dx && dx<0.47)) && y<207.){
      sky=vec3<f32>(103.,63.,49.)-vec3<f32>(24.,17.,12.)*l+r*12.;
   }
 }
 if(y>=194.-high*10.){sky=vec3<f32>(197.,116.,72.)-(y-195.)*1.4+vnoise(p,5.)*19.;}
 if(y>=213. && y<217. && x>30. && x<359.){sky=vec3<f32>(72.,41.,35.);}
 if(g.ground.y<0.5){sky*=vec3<f32>(0.92,0.94,1.12);}
 return sky+(n-0.5)*11.;
}
fn floor_colour(p:vec2<f32>)->vec3<f32>{
 if(g.ground.x>0.5){return paddock(p);}
 let m=world_at((p-g.view.xy*0.5)*5.+g.view.xy*0.5)/g.blink[124].w;
 var w=m*12.;
 var best=9999.;var s=0.;var tangent=vec2<f32>(1.,0.);var delta=vec2<f32>(0.);
 for(var i=0;i<i32(g.ground.y);i+=2){
    let seg=g.blink[i];let a=m-seg.xy;
    let u=clamp(dot(a,seg.zw)/dot(seg.zw,seg.zw),0.,1.);
    let r=a-u*seg.zw;let d=dot(r,r);
    if(d<best){best=d;tangent=seg.zw;delta=r;s=g.blink[i+1].x+g.blink[i+1].y*u;}
 }
 let wet=g.ground.w>0.5;
 let region=i32(g.blink[126].x);
 let bumps=g.blink[125];
 let base=select(s,g.ground.z-s,wet);
 var km=base;
 var dist=sqrt(best)*12.;
 var ridge=0.;
 var grade=0.;
 var crest=0.;
 var paint=0.;
 var hazard=false;
 if(dist<95.){
   let dir=normalize(tangent);
   let normal=vec2<f32>(-dir.y,dir.x);
   let lateral=dot(delta,normal);
   let lift=g.cam.wz*sqrt(1.-g.view.z*g.view.z)/g.view.z;
   let travel=dot(lift,dir)*select(1.,-1.,wet);
   let side=dot(lift,normal);
   // Invert the isometric height offset on the local road plane. Both
   // directions use the same physical station and suspension profile.
   for(var i=120;i<=124;i++){
     let wash=i==124;
     let ramp=g.blink[select(i,125,wash)];
     if(abs(base-ramp.x)>ramp.y+1.5){continue;}
     var z=0.;
     var d=lateral;
     for(var j=0;j<3;j++){
       km=base+travel*z;
       d=lateral+side*z;
       let u=clamp((km-ramp.x)/ramp.y,-1.,1.);
       if(wash){
         let phase=km*bumps.w+d*0.6;
         let strength=1.-abs(u);
         z=bumps.z*strength*(1.+cos(phase));
         ridge=cos(phase)*strength;
         grade=sin(phase)*strength;
       }else{
         crest=0.5*(1.+cos(u*3.141593));
         z=ramp.z*crest;
         grade=sin(u*3.141593);
       }
     }
     let edgeFade=1.-smoothstep(5.3,7.3,abs(d));
     dist=mix(dist,abs(d)*12.,edgeFade);
     w+=lift*z*12.*edgeFade;
     let offset=km-ramp.x;
     let approach=select(offset,-offset,wet);
     if(abs(offset)<ramp.y){
       hazard=true;
       let stripe=fract((approach+ramp.y)*0.63+abs(d)*0.52);
       if(abs(d)>4.65 && abs(d)<5.65){paint=select(-1.,1.,stripe>0.44);}
       if(!wash && abs(offset)<0.17 && abs(d)>2.7){paint=1.;}
     }
     if(abs(approach+ramp.y)<0.28 && abs(d)>1.3 && abs(d)<5.65){paint=1.;}
     break;
   }
 }
 let grit=hash2(vec2<i32>(w));
 let patchNoise=vnoise(w,21.);
 let fine=vnoise(w,4.);

 let edge=dist+fine*4.+patchNoise*5.+grit*3.;
 if(edge>83.){
   let shore=select(38.,42.+sin(m.x*0.043)*1.25,region==1);
   if((region<=1 || region==6) && m.y<shore+patchNoise){
    let foam=vnoise(w*vec2<f32>(0.5,2.)+g.wind.w*4.,6.);
    if(m.y>shore-0.7+patchNoise){return vec3<f32>(193.,243.,223.);}
    return mix(vec3<f32>(21.,107.,153.),vec3<f32>(29.,181.,179.),smoothstep(shore-12.,shore,m.y))+vec3<f32>(24.,54.,49.)*foam+select(0.,53.,foam>0.8);
   }
   let field=vnoise(w,91.)*0.6+patchNoise*0.3+fine*0.1;
   var c=vec3<f32>(88.,128.,60.);
   if(field>0.34){c=vec3<f32>(123.,153.,66.);}
   if(field>0.51){c=vec3<f32>(160.,170.,69.);}
   if(field>0.66){c=vec3<f32>(198.,178.,84.);}
   if(edge<90.||field>0.79){c=vec3<f32>(194.,135.,74.);}
   if(region==1){
     c=mix(vec3<f32>(116.,147.,83.),vec3<f32>(221.,198.,128.),smoothstep(0.34,0.65,field));
     if(edge<93. || m.y<shore+3.){c=vec3<f32>(237.,207.,146.);}
   }
   if(region==2){
     c=mix(vec3<f32>(34.,77.,61.),vec3<f32>(110.,145.,77.),smoothstep(0.2,0.8,field));
     if(edge<96.||field<0.24){c=vec3<f32>(126.,111.,87.);}
   }
   if(region==3){
     let band=floor((w.y+vnoise(w,58.)*90.)/16.);
     c=mix(vec3<f32>(136.,74.,66.),vec3<f32>(227.,156.,94.),field)+fract(band*0.723)*22.;
     if(edge<98.){c=vec3<f32>(168.,86.,57.);}
   }
   if(region==4){
     let bands=floor((w.y-w.x*0.36+vnoise(w,80.)*124.)/29.);
     c=mix(vec3<f32>(154.,83.,85.),vec3<f32>(244.,186.,126.),field);
     c+=fract(bands*0.382)*21.;
     if(edge<96.){c=vec3<f32>(164.,90.,64.);}
   }
   if(region==5){
     c=mix(vec3<f32>(122.,161.,194.),vec3<f32>(240.,246.,253.),smoothstep(0.18,0.65,field));
     if(edge<106.){c=select(vec3<f32>(133.,158.,191.),vec3<f32>(238.,251.,255.),edge<95.);}
   }
   if(region>=6){
     // Use discrete terrain ramps to keep the long sheets compact.
     let t=floor(clamp(field+(fine-0.5)*0.18+(grit-0.5)*0.09,0.,1.)*7.)/7.;
     if(region==6){c=mix(vec3<f32>(114.,136.,61.),vec3<f32>(240.,197.,123.),t);}
     if(region==7){c=mix(vec3<f32>(47.,87.,67.),vec3<f32>(160.,161.,80.),t);}
     if(region==8){c=mix(vec3<f32>(119.,87.,75.),vec3<f32>(225.,175.,111.),t);}
     if(edge<91.){c=mix(vec3<f32>(88.,79.,73.),vec3<f32>(193.,164.,127.),t);}
     return c;
   }
   return c+(fine-0.5)*21.+(grit-0.5)*13.+select(0.,32.,grit>0.976);
 }
 let groove=abs(dist-18.-patchNoise*4.);
 let shade_groove=select(0.,-13.,groove<6.)+select(0.,-11.,groove<2.);
 var c=vec3<f32>(222.,156.,95.)+shade_groove;
 if(edge>73.){c=vec3<f32>(172.,102.,62.);}
 if(edge>79.){c=vec3<f32>(143.,87.,55.);}
 if(region==1){c=c*vec3<f32>(1.02,1.12,1.22);}
 if(region==2){
    c=c*vec3<f32>(0.67,0.75,0.87);
    if(patchNoise+fine*0.15>0.79){c=mix(c,vec3<f32>(170.,195.,202.),0.66);}
 }
 if(region==3){c=c*vec3<f32>(0.98,0.83,0.82);}
 if(region==4){c=c*vec3<f32>(1.05,1.10,1.32);}
 if(region==5){
    c=vec3<f32>(166.,192.,212.)+shade_groove*1.7;
    if(edge>72.){c=vec3<f32>(111.,142.,174.);}
    if(patchNoise>0.67){c+=vec3<f32>(22.,21.,19.);}
 }
 // Distinct passing stones and short cuts along the graded road edge.
 let stone=hash2(vec2<i32>(floor(w/3.)));
 if(dist>29. && stone>0.962){
   c+=select(-45.,28.,fract(w.y/3.)<0.33);
 }
 if(dist>63. && dist<74. && fract(s/5.)<0.10){c*=0.84;}
 if(wet){c*=0.81;if(patchNoise+fine*0.15>0.79){c=mix(c,vec3<f32>(153.,173.,177.),0.67);}}
 if(region>=6){
    let coarse=vnoise(w,85.);
    let wear=smoothstep(3.,10.,abs(dist-22.-patchNoise*5.));
    let lane=vec3<f32>(94.,94.,99.)+floor((patchNoise*0.4+fine*0.28+coarse*0.32+grit*0.15)*7.)*4.-18.;
    c=lane+floor(wear*3.)*4.;
    if(region==7){
       c=c*vec3<f32>(0.77,0.84,0.94);
       if(patchNoise+fine*0.18>0.81){c+=vec3<f32>(37.,46.,50.);}
    }
    if(region==8){ c*=vec3<f32>(1.12,1.04,0.96); }
    // Painted edge lines, expansion joints, chipped centre dashes.
    let stripe=vec3<f32>(235.,230.,199.)-floor(grit*4.)*6.;
    if(dist>69.){c=vec3<f32>(105.,91.,77.)+floor((grit+fine)*3.)*11.;}
    else if(abs(dist-62.)<2.1){c=stripe;}
    else if(dist<1.6 && fract(s/10.)<0.44 && grit>0.08){c=select(stripe,vec3<f32>(242.,188.,62.),region==7);}
    if(dist>64. && dist<70. && region==8 && fract(s/44.)<0.56){c=select(stripe,vec3<f32>(196.,51.,45.),fract(s/3.6)<0.5);}
    if(fract((s+fine*0.42)/38.)<0.005 && dist<60.){c*=0.71;}
 }
 if(hazard){
   // Alternating sunlit lips and shadowed troughs pick out the bumps.
   c=c*(1.-grade*0.30+ridge*0.12+crest*0.14);
   if(ridge>0.55){c+=vec3<f32>(27.,25.,19.);}
   if(crest>0.965){c+=vec3<f32>(19.,16.,12.);}
 }
 if(paint>0.){c=vec3<f32>(255.,201.,49.);}
 if(paint<0.){c=vec3<f32>(52.,42.,39.);}
 if(min(abs(s),abs(g.ground.z-s))<0.96&&dist<70.){
  c=select(vec3<f32>(252.,238.,199.),vec3<f32>(32.,37.,47.),(i32(dist/8.)+i32(s*1.5))%2==0);
 }
 if(region>=6){return c;}
 return c+(grit-0.5)*21.+(patchNoise-0.5)*16.+(fine-0.5)*13.+select(0.,-33.,grit<0.027);
}
fn shade(p:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{return colour;}
