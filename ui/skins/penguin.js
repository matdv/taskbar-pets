function oval(x,y,a,b,color,angle=0) {
  ctx.beginPath(); ctx.ellipse(x,y,a,b,angle,0,Math.PI*2);
  ctx.fillStyle=color; ctx.fill();
}
function draw(t,step,sleep,wave,jump) {
  const ink="#000",snow="#fffdf3", black="#111";
  ctx.translate(0,-jump);
  for(const side of [-1,1]){
    const lift=Math.max(0,side*step), a=side*(13+7*step);
    oval(a,-7-lift*7,14,7,ink,-.28*lift);
    oval(a,-7-lift*7,12,5,"#ffae36",-.28*lift);
  }
  ctx.translate(0,-48-4*Math.abs(step)-wave*3);
  if(sleep){ctx.translate(0,9+2*Math.sin(t*2));ctx.scale(1,.82);ctx.rotate(.12)}
  ctx.rotate(step*.095);
  oval(32,10,9,19,ink,-.44+.24*step);
  oval(0,8,36,35,ink); oval(3,10,31,30,"#dedede");oval(5,8,29,28,snow);
  ctx.save();
  if(attention==="thinking"){ctx.translate(0,-2);ctx.rotate(-.16+.065*Math.sin(3*t))}
  oval(0,-14,39,35,ink);oval(0,-16,36,31,black);
  oval(-7,-8,20,22,snow);oval(17,-8,18,22,snow);oval(5,1,23,17,snow);
  for(const i of [-1,1]){
    const eye=6+15*i+(attention==="thinking"?3:0),ey=attention==="thinking"?-16:-13;
    oval(6+22*i,-3,6,3.8,attention==="error"?"#ff543c":"#ff9c99");
    if(sleep || t%4.3<.14 || attention==="error") oval(eye,-12,6,1.7,ink,attention==="error"?i*.35:0);
    else {oval(eye,ey,5.6,7,ink);oval(eye-1.6,ey-2.5,2.1,2.2,"white")}
  }
  oval(7,-4,8,5,"#eb7421");oval(7,-5.5,7.7,3.8,"#ffc347");
  ctx.restore();
  if(attention==="thinking"){
    for(let i=0;i<3;i++)oval(39+12*i,-30-6*Math.sin(6*t-i),4.5,4.5,"#ffd260");
  } else if(sleep || attention){
    ctx.save();if(dir<0)ctx.scale(-1,1);
    if(attention==="wait")ctx.translate(0,5*Math.sin(t*7));
    ctx.font=attention==="wait"?"bold 39px sans-serif":"bold 34px sans-serif";ctx.fillStyle="#f8c858";
    ctx.fillText(sleep?"z":attention==="error"?"!":"?",dir<0?-57:36,-25);
    if(sleep){ctx.font="bold 26px sans-serif";ctx.fillText("z",dir<0?-72:58,-42)}
    ctx.restore();
  }
  ctx.translate(-27,4);ctx.rotate(.42+.35*step+wave*(1.68+.34*Math.sin(14*t)));
  oval(0,11,10,20,ink);oval(1,9,7,17,black);
}
