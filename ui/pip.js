const canvas = document.querySelector("canvas"), ctx = canvas.getContext("2d");
let config, count=0, attention="", finish=0, x=0, dir=1, phase=0, last=0;
window.pipUpdate=(cfg,status)=>{
  const n=status.count;
  if(count && !n && !status.attention) finish=performance.now()+1050;
  if(n || status.attention) finish=0;
  config=cfg; count=n; attention=status.attention;
};
function tick(now){
  const done=finish>now, sleep=!count&&!attention&&!done;
  setTimeout(()=>requestAnimationFrame(tick),sleep?140:19);
  if(!config)return;
  const w=canvas.clientWidth,h=canvas.clientHeight,r=devicePixelRatio;
  if(canvas.width!==Math.round(w*r)||canvas.height!==Math.round(h*r)){
    canvas.width=Math.round(w*r);canvas.height=Math.round(h*r);
  }
  ctx.setTransform(r,0,0,r,0,0);ctx.clearRect(0,0,w,h);
  const a=w*config.start/100,b=w*config.end/100,scale=h/34;
  const left=a+21*scale,right=b-21*scale;
  if(left>=right)return;
  const dt=Math.min(.09,(now-last)/1000);last=now;
  x=Math.max(left,Math.min(right,x));
  if(sleep){x=left;dir=1}
  if(count&&!attention){
    const speed=count>1?1.55:1;
    x+=dir*dt*49*speed*scale;phase+=dt*10.4*speed;
    if(x>=right||x<=left){dir*=-1;x=Math.max(left,Math.min(right,x))}
  }
  ctx.save();ctx.beginPath();ctx.rect(a,0,b-a,h);ctx.clip();
  ctx.translate(x,h*.955);ctx.scale(dir*.235*scale,(done?.244:.305)*scale);
  draw(now/1000,count&&!attention?Math.sin(phase):0,sleep,attention==="wait"?1:0,done?25*Math.abs(Math.sin((finish-now)*Math.PI/525)):0);
  ctx.restore();
}
requestAnimationFrame(tick);
