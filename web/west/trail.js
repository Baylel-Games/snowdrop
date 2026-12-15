(() => {
  const $ = id => document.getElementById(id);
  const stage = $('stage');
  const canvas = $('game');
  const icon = (id,name) => $(id).querySelector('use').setAttribute('href','#'+name);
  const label = (id,text) => {if ($(id).textContent !== text) $(id).textContent = text;};

  // Hand-cut slab capitals. A repeatable set of tiny nicks wears through the ink.
  const glyphs = {
    L:'M1 1H22V6H17V40H24L26 30H31V47H1V42H5V6H1Z',
    A:'M1 47V42H4L11 6H8V1H27V6H25L32 42H35V47H17V42H21L20 35H11L10 42H14V47ZM12 29H19L15.5 10Z',
    S:'M1 6L6 1H29V16H23L21 8H12V18L29 25V41L24 47H1V32H7L9 40H18V30L1 23Z',
    T:'M1 1H33V18H28L26 7H23V42H27V47H7V42H11V7H8L6 18H1Z',
    B:'M1 1H26L31 6V20L27 23L32 27V42L27 47H1V42H5V6H1ZM16 7V20H21V7ZM16 26V41H21V26Z',
    E:'M1 1H31V16H25L24 7H16V21H20V17H24V31H20V27H16V41H24L25 32H31V47H1V42H5V6H1Z',
    N:'M1 1H16L26 29V6H22V1H36V6H33V47H22L11 18V42H15V47H1V42H4V6H1Z',
    D:'M1 1H25L32 8V40L25 47H1V42H5V6H1ZM16 7V41H21V7Z'
  };
  let pen=0, type='', marks='',seed=81;
  function noise(){seed=seed*16807%2147483647;return seed/2147483647;}
  for(const letter of 'LAST BEND'){
    if(letter===' '){pen+=13;continue;}
    type+='<path transform="translate('+pen+' 0)" fill-rule="evenodd" d="'+glyphs[letter]+'"/>';
    pen+=({A:36,T:34,N:37,S:31,L:32})[letter]||33;
  }
  for(let n=0;n<1180;n++){
    const x=(noise()*pen).toFixed(2),y=(noise()*48).toFixed(2);
    marks+='M'+x+' '+y+'h'+(.2+noise()*1.25).toFixed(2)+'v'+(.15+noise()*.78).toFixed(2)+'h-1z';
  }
  $('mast').setAttribute('viewBox','0 0 '+pen+' 48');
  $('mast').innerHTML='<defs><mask id="ink"><rect width="100%" height="100%" fill="white"/><path fill="black" d="'+marks+'"/></mask></defs><g mask="url(#ink)">'+type+'</g>';

  const goals = ['Ride east to the telegraph office','Find the mail wagon at Salt Wash','Ride to the chapel at Bell Hill','Reach Last Bend depot','The night mail is leaving'];
  const actions = ['Take telegram','Collect mailbag','Ring the bell','Signal the train'];
  const news = ['The night train needs its mail. Five letters blew loose on the trail.',
    'One last pickup. Ring the chapel bell for the postmaster.',
    'The whistle’s close. Get the mail aboard at Last Bend.'];
  const cues = ['','wire','fire','bell','train','jump','bump','win','letter'];
  let held=0, pressed=0, muted=false, prevTime=-1, noticeEnd=0, oldAction='', panel='', isPaused=false, done=false;
  const press = n => {pressed|=n; canvas.focus({preventScroll:true});};
  const mute = () => {
    muted=!muted;
    score.mute(muted);
    icon('audio',muted?'quiet':'sound');
    $('audio').setAttribute('aria-label',muted?'Enable sound':'Mute sound');
    canvas.focus();
  };
  const full = () => {
    if(document.fullscreenElement) document.exitFullscreen().catch(()=>{});
    else if(document.fullscreenEnabled) stage.requestFullscreen().catch(()=>{});
    canvas.focus();
  };
  if(!document.fullscreenEnabled) $('full').hidden=true;
  document.addEventListener('fullscreenchange',()=>icon('full',document.fullscreenElement?'shrink':'expand'));
  $('menu').onclick=$('continue').onclick=()=>press(128);
  $('viewMode').onclick=()=>press(512);
  $('restart').onclick=()=>press(256);
  $('audio').onclick=mute;
  $('full').onclick=full;
  window.addEventListener('keydown',e=>{
    if(e.repeat||e.ctrlKey||e.altKey||e.metaKey) return;
    score.unlock();
    if(e.code==='KeyM')mute();
    if(e.code==='KeyF')full();
    if(e.code==='Enter'&&e.target===canvas){
      if(isPaused) press(128);
      if(done) press(256);
    }
  },true);
  window.addEventListener('pointerdown',()=>score.unlock(),true);
  document.addEventListener('visibilitychange',()=>{
    if(document.hidden){held=0;if(!isPaused&&!done)pressed|=128;}
  });
  document.querySelectorAll('[data-press]').forEach(button=>{
    button.onpointerdown=()=>press(Number(button.dataset.press));
  });
  const gallop=document.querySelector('[data-held]');
  gallop.onpointerdown=e=>{gallop.setPointerCapture(e.pointerId);held|=64;};
  gallop.onlostpointercapture=()=>{held&=~64;};
  const pad=$('pad'), knob=pad.querySelector('i');
  function drag(e){
    if(!pad.hasPointerCapture(e.pointerId))return;
    const r=pad.getBoundingClientRect();
    const x=(e.clientX-r.left)/r.width-.5, y=(e.clientY-r.top)/r.height-.5;
    const k=1/Math.max(1,Math.hypot(x,y)*3.1);
    knob.style.transform='translate('+x*k*215+'%,'+y*k*215+'%)';
    held=(held&~15)|(x<-.10?1:x>.10?2:0)|(y<-.13?4:y>.13?8:0);
  }
  pad.onpointerdown=e=>{pad.setPointerCapture(e.pointerId);drag(e);};
  pad.onpointermove=drag;
  pad.onlostpointercapture=()=>{held&=~15;knob.style.transform='';};
  function showPanel(kind,elapsed,letters){
    if(panel===kind)return;
    panel=kind;
    $('modal').hidden=!kind;
    $('continue').hidden=done;
    icon('menu',isPaused?'resume':'pause');
    $('menu').setAttribute('aria-label',isPaused?'Resume':'Pause');
    if(!kind)return;
    const perfect=letters===5;
    label('chapter',done?'Last Bend':'The Night Mail');
    $('modal').querySelector('h1').textContent=done?(perfect?'All letters home':'Mail dispatched'):'Ride paused';
    label('summary',done?(perfect?'Every letter made the train. The valley sleeps tonight.':'The mailbag is aboard. Ride again to recover every lost letter.'):
      'Ride with WASD or the arrows. Hold Shift to gallop, jump with Space and use E at each stop. Press C to change the view. Each lost letter restores your horse’s stamina.');
    label('times',letters+' / 5 letters   ·   '+elapsed.toFixed(1)+' seconds');
    label('restart',done?'Ride again':'Restart');
  }
  function notice(text, t, life){
    label('message',text);
    noticeEnd=t+life;
  }
  window.westFrame = (t,elapsed,x,y,speed,lift,dusk,stop,left,letters,stamina,paused,outro,cue,rock)=>{
    if(prevTime<0) {
      label('status','');
      canvas.focus();
    }
    if(t<prevTime) { noticeEnd=0; label('message',''); held=0; }
    prevTime=t;
    isPaused=paused;
    done=outro>=4.8;
    score.update(t,speed,lift>1,dusk,paused);
    if(cue) score.cue(cues[cue]);
    if(cue>0 && cue<=3)notice(news[cue-1],t,3.8);
    if(cue===8)notice('Lost letter recovered  ·  '+letters+' of 5',t,1.55);
    if(cue===6)notice('Rough ground. Steer clear or jump.',t,1.75);
    if(cue===4)noticeEnd=0;
    $('message').style.opacity=t<noticeEnd?'1':'0';
    const intro=elapsed===0;
    stage.classList.toggle('opening',intro);
    stage.classList.toggle('playing',!intro);
    stage.classList.toggle('paused',paused);
    stage.classList.toggle('finished',done);
    const distance=Math.hypot(left,920-y);
    const near=stop<4 && distance<=116;
    const direction=Math.abs(left)>Math.abs(920-y) ? (left>0?'east':'west') : (y>920?'north':'south');
    const head=stop===4?'Delivery complete':intro?'First stop  ·  01 / 04':
      'Stop 0'+(stop+1)+' / 04   ·   '+(near?'Arrived':Math.ceil(distance/10)+' m '+direction);
    label('heading',head);
    label('task',stop===0 && !intro?'Reach the telegraph office':goals[stop]);
    label('mail',letters+' / 5');
    $('power').firstElementChild.style.transform='scaleX('+stamina+')';
    $('power').firstElementChild.style.background=stamina<.23?'#ee5637':'';
    const padMode=matchMedia('(pointer:coarse)').matches;
    const prompt=near?'<kbd>'+(padMode?'Use':'E')+'</kbd>'+actions[stop]:
                 rock && lift<2 && stop<4 ?(padMode?'Jump':'<kbd>Space</kbd>Jump'):'';
    if(prompt!==oldAction){$('action').innerHTML=prompt;oldAction=prompt;}
    showPanel(done?'won':paused?'pause':'',elapsed,letters);
    const flags=held|pressed;
    pressed=0;
    return flags;
  };
})();
