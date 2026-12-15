fn horizon_row() -> f32 {
    return g.view.y * .5 + g.shake.y + (g.ground.w - g.cam.y) * g.view.z;
}
// Last Bend. One unit of elevation is one pixel at the low-resolution target.
// Positive elevation faces the sky. Distant ridge lines track the camera at different rates.
fn ridge(x: f32, seed: f32, scale: f32) -> f32 {
    let v = vec2<f32>(floor(x), seed);
    return 0.53*vnoise(v, scale) + 0.27*vnoise(v, scale*.42) +
           0.14*vnoise(v, scale*.12) + 0.06*vnoise(v, scale*.045);
}

// Flat summits with a sheer sandstone face, broken spires and a skirt of scree.
fn buttes(x: f32, seed: f32) -> f32 {
    let id = i32(floor(x/190.0));
    let a = hash2(vec2<i32>(id, i32(seed)));
    let z = x - f32(id)*190.0 - 82.0 - 32.0*a;
    let v = ridge(x,seed,18.0);
    let r = abs(z) + 7.0*v;
    let top = 33.0 + a*46.0;
    let spire = min(top*(0.6+a*0.52), (6.0+5.0*a-abs(z + 35.0))*9.0);
    let bluff = min(top, (14.0+30.0*a-r)*7.0 + 26.0);
    return max(0.0,max(max(bluff,spire),31.0 - .52*r + 9.0*v)) + 6.0*v;
}
fn west_sun() -> vec2<f32> {
    return vec2<f32>(g.view.x*.527+sin(g.cam.x*.00062)*16.0, horizon_row()-67.0+68.0*g.ground2.y);
}
fn west_sky(p: vec2<f32>, h: f32) -> vec3<f32> {
    let t = g.wind.w;
    let dusk = g.ground2.y;
    let blue = smoothstep(.28,1.0,dusk);
    let d = length(p-west_sun());
    let glare = exp(-d*.010);
    let k = clamp(h/184.0,0.0,1.0);
    var sky = mix(vec3<f32>(255,166,66),vec3<f32>(218,60,35),smoothstep(.06,.53,k));
    sky = mix(sky,vec3<f32>(63,22,44),smoothstep(.4,.99,k));
    sky = mix(sky,mix(vec3<f32>(235,89,52),vec3<f32>(24,20,48),smoothstep(.0,.73,k)),blue);
    sky += glare * vec3<f32>(103,104,28) * (1.-.56*blue);
    let star = hash2(vec2<i32>(p));
    if (star > .9984 && k > .54) { sky += vec3<f32>(124,103,87)*blue*(.7+.3*sin(t*1.6+star*17174.)); }
    if d < 34.0 {
        sky = mix(vec3<f32>(255,255,194),vec3<f32>(255,154,49), clamp((p.y-west_sun().y+29.)/70.+dusk*.26,0.,1.));
    } else {
        sky += vec3<f32>(53.,40.,18.)*exp((34.-d)*.09);
    }

    // Clusters of anvil clouds with hot lower edges and thin high streamers.
    let cp = vec2<f32>(floor(p.x+g.cam.x*.029+t*2.7),floor(p.y)*3.25);
    let a = vnoise(cp,107.)*.5 + vnoise(cp*vec2<f32>(1.,1.22),47.)*.26 +
            vnoise(cp,22.)*.15 + vnoise(cp,8.)*.065 + vnoise(cp,4.)*.025;
    let alpha = a + k*.12 - .51;
    let warmth = vec3<f32>(251,89,31) + vec3<f32>(77,139,62)*glare;
    let shade = mix(vec3<f32>(130,37,43),vec3<f32>(41,21,41),clamp(k*1.25+blue*.38,0.,1.));
    if alpha > -.035 {
        let thick = floor(smoothstep(-.02,.16,alpha)*6.)/6.;
        let lit = mix(warmth,shade, .1+thick*.88);
        sky = mix(sky, lit, (.34+.64*thick)*smoothstep(-.04,.015,alpha)*smoothstep(5.,40.,h));
    }
    let stream = vnoise(vec2<f32>(p.x*.37+t*1.4,p.y*3.1),12.);
    if stream > .76 && a>.345 && h>27. {
        sky = mix(sky,mix(warmth,shade,.48),.34);
    }

    let x = p.x + floor(g.cam.x*.061);
    let far = 7.+ridge(x,25.,95.)*63.+10.*sin(x*.01);
    if h < far {
        sky = mix(vec3<f32>(189,65,41),vec3<f32>(85,41,66),blue)+vec3<f32>(104,84,38)*glare;
    }
    let mx = p.x + floor(g.cam.x*.102) + 63.;
    let butte = buttes(mx,42.)*.91 + ridge(mx,37.,82.)*18.-2.;
    if h < butte {
        let shade2 = mix(vec3<f32>(124,42,45),vec3<f32>(59,32,58),blue);
        let streak = vnoise(vec2<f32>(mx+floor(h*.12),h*.085),5.);
        let strata = vnoise(vec2<f32>(mx*.07,h),5.);
        let face = select(0.,1.,streak*.67+strata*.33>.58);
        let strata_light = select(.0,.75,strata>.76);
        sky = shade2 + (face+strata_light)*vec3<f32>(18,6,2) + vec3<f32>(109,56,18)*glare;
        if h > butte-1.6 { sky += vec3<f32>(36,17,5); }
        sky += vec3<f32>(58,39,13)*(1.-smoothstep(0.,38.,h))*(1.-blue*.7);
    }
    let nx = p.x + floor(g.cam.x*.22);
    let near = ridge(nx,789.,121.)*41. + 5.0*sin(nx*.043);
    if h < near {
        sky = mix(vec3<f32>(83,32,42),vec3<f32>(45,26,52),blue) +
              vec3<f32>(52,32,8)*(1.-smoothstep(1.,23.,h)) + vec3<f32>(52,25,5)*glare;
    }
    let low = p.x + floor(g.cam.x*.46);
    let bank = ridge(low,32.,48.)*19.-2.;
    if h < bank { sky = mix(vec3<f32>(57,28,38),vec3<f32>(37,24,44),blue) + vec3<f32>(25,11,3)*glare; }
    return sky;
}

fn trail_floor(w: vec2<f32>, p: vec2<f32>, h: f32) -> vec3<f32> {
    let grain = hash2(vec2<i32>(w));
    let n = vnoise(w,28.);
    let r = vnoise(vec2<f32>(w.x*.27,w.y),12.);
    let dry = vnoise(w*vec2<f32>(.4,1.),70.);
    let ruts = 8.*sin(w.x*.016)+4.*sin(w.x*.028);
    let y = w.y-g.ground.y-ruts;
    let edge = abs(y) + (n-.5)*68. + (grain-.5)*13.;
    let lane = 1.-smoothstep(g.ground.z-36.,g.ground.z+3.,edge);
    let dirt = floor((n*.22+r*.33+dry*.45+grain*.08)*8.)/8.;
    let light = exp(-abs(p.x-west_sun().x)*.006);
    var c = mix(vec3<f32>(47,26,34),vec3<f32>(130,61,40),dirt);
    c = mix(c,vec3<f32>(123,52,37)+dirt*vec3<f32>(94,66,34),lane);
    let rut = abs(abs(y)-45.)+n*4.;
    if rut<8. && r>.27 { c *= .82; }
    if rut>8. && rut<12. && n>.34 { c += vec3<f32>(13,8,2); }
    if grain > .954 && r > .53 { c += vec3<f32>(34,24,13); }
    if grain < .027 { c *= .78; }
    // A ribbon of wet clay out on the flats. A broken reflection reaches the road.
    let pool = smoothstep(1280.,1780., w.x)*(1.-smoothstep(2280.,2720.,w.x))
             + smoothstep(5130.,5540.,w.x)*(1.-smoothstep(6130.,6460.,w.x));
    if pool>.16 && dry*.8+n*.2 < pool*.89 && y < -116. {
        let ripple = vnoise(vec2<f32>(w.x*.11+g.wind.w*4.,w.y),5.);
        c = mix(vec3<f32>(72,41,51),vec3<f32>(187,80,54),floor(ripple*4.)*.25);
        if ripple>.52 && light>.57 { c += vec3<f32>(135,97,37)*light; }
    }
    c += vec3<f32>(56,32,9)*light*(.42+.58*lane)*(.25+.75*r);
    c = mix(c,vec3<f32>(177,68,42) + light*vec3<f32>(60,33,13), .61*(1.-smoothstep(0.,42.,-h)));
    c *= 1.-smoothstep(120.,366.,y)*.66;
    return mix(c,c*vec3<f32>(.46,.63,.88)+vec3<f32>(8,5,16),g.ground2.y);
}

// Project the height buffer onto the ground along the falling sun. A ray only visits
// the relevant layers above the ground. The small tolerance keeps posts continuous.
fn west_shadow(p: vec2<f32>) -> f32 {
    let left = .35 + .53*g.ground2.y + (west_sun().x-p.x)*.002;
    for (var z=4.; z<146.; z+=4.) {
        let u = p + vec2<f32>(left*z,-1.47*z);
        let high = f32(height_at(vec2<i32>(u)));
        if high>0. && abs(high-z)<3.7 { return .55+z*.0014; }
    }
    return 1.;
}
fn frontier_light(pos: vec2<f32>, fx: bool) -> vec4<f32> {
    let p = vec2<i32>(pos);
    let info = info_at(p);
    let obj = (info.g & OBJECT)!=0u;
    let lamp = (info.g & LAMP)!=0u;
    let h = horizon_row()-pos.y;
    let z = f32(info.r);
    let world = world_at(pos+vec2<f32>(0,z));
    let t = g.wind.w;
    let dusk = g.ground2.y;
    let sky = !obj && h>0.;
    let glare = exp(-length(pos-west_sun())*.012);
    let noise = hash2(p);
    var c = vec3<f32>(0.);
    if sky {
        c = west_sky(pos,h);
    } else {
        if obj {
            let paint = textureLoad(colour_tex,p,0).rgb*255.;
            let face = select(-1,1,pos.x<west_sun().x);
            let above = height_at(p-vec2<i32>(0,1));
            let side = height_at(p+vec2<i32>(face,0));
            let top = f32(above)<=z-1.0;
            let sunlit = top || f32(side)<z-2.;
            let shadow = f32(above)>z+3. || f32(side)>z+3.;
            let near = smoothstep(1170.,1410.,world.y);
            let far = 1.-smoothstep(625.,797.,world.y);
            c = paint*g.grade_mul.xyz+g.grade_add.xyz;
            if shadow { c *= vec3<f32>(.81,.81,.9); }
            if sunlit { c += vec3<f32>(66,34,8)*(.52+glare)*(1.-dusk*.76); }
            if paint.r>224. && paint.g>128. && paint.b<100. {
                c += vec3<f32>(37,21,3)*(1.+dusk);
            }
            let at_rider = 1.-smoothstep(39.,63.,length((world-g.ground2.xz)*vec2<f32>(1.,.86)));
            c = mix(c,vec3<f32>(134,56,49)-vec3<f32>(62,23,3)*dusk,far*.56*(1.-at_rider));
            c *= 1.-.47*near*(1.-at_rider);
            if lamp { c = paint; }
        } else {
            c = trail_floor(world,pos,h);
            var shade = west_shadow(pos);
            if (info.g & SHADOW)!=0u { shade = min(shade,.61); }
            c *= mix(vec3<f32>(.95,1.,1.16),vec3<f32>(1.),shade)*shade;
            let off = (world-g.ground2.xz)/vec2<f32>(30.,26.);
            c *= (1.-.59*max(0.,1.-dot(off,off))*(1.-g.ground2.w*.012));
        }
        // Pools of light overlap. Filter by elevation so only the lower boards catch firelight.
        if !lamp {
            for (var i=0; i<i32(g.grade_add.w); i++) {
                let l = g.lights[i];
                let range = (world-l.xy)*vec2<f32>(1.,.61);
                let dist = length(vec3<f32>(range,(z-22.)*.88))/l.z;
                if dist < 1. {
                    let falloff = (1.-dist)*(1.-dist);
                    c += (vec3<f32>(52.)+c*.56)*g.light_col[i].rgb*falloff*l.w*1.55;
                }
            }
        }
        // Suspended red dust crossing the trail. Keep the rider legible.
        let drift = vnoise(vec2<f32>(world.x*.26+t*8.,world.y*.31+t*1.8),32.);
        let mist = smoothstep(.41,.89,drift)*(1.-smoothstep(12.,65.,z));
        c += vec3<f32>(44,19,6)*mist*(1.-dusk*.45);
        c += glare*vec3<f32>(37,16,2)*(1.-dusk*.47);
    }
    if g.light.w>.5 {
        var glow = vec3<f32>(0.);
        if fx { glow=halo_fx(p); } else { glow=halo(p); }
        c += glow * vec3<f32>(1.,.84,.5);
    }
    if fx {
        let f = textureLoad(fx_tex,p,0);
        c = c*(1.-f.a)+f.rgb*255.;
    }
    let screen = pos/g.view.xy*2.-1.;
    let vig = smoothstep(.28,1.88,dot(screen,screen));
    c *= 1.-.3*vig;
    c = floor((c+(noise-.5)*4.)/3.+.5)*3.;
    return vec4<f32>(c/255.,1.);
}

