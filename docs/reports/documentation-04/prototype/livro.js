// Conta a parte: nao usa o programa em Rust.
const a=(p,q,k=1)=>p.map((x,i)=>x+k*q[i]),d=(p,q)=>p[0]*q[0]+p[1]*q[1]+p[2]*q[2],u=p=>{const l=Math.hypot(...p);return p.map(x=>x/l)};
const E=1e-5,L=[-10,10,-10],s=Math.SQRT1_2,I=[0,-s,s],P=[0,-1,-2];
// refracao no chao, normal (0,1,0), ar 1 -> vidro 1.5
const r=1/1.5,ci=s,ct=Math.sqrt(1-r*r*(1-ci*ci)),D=[0,-ct,I[2]*r];
// bola de raio 1 em (0,-3.5,-0.5)
const C=[0,-3.5,-.5],O=[0,-1-E,-2],m=a(O,C,-1),b=d(m,D),t=-b-Math.sqrt(b*b-(d(m,m)-1)),H=a(O,D,t),N=u(a(H,C,-1)),Q=a(H,N,E);
const lv=u(a(L,Q,-1)),cos=d(lv,N),R=a(N.map(x=>x*2*cos),lv,-1),sp=Math.pow(Math.max(0,d(R,D.map(x=>-x))),200)*.9;
// o raio de sombra cruza o chao, uma vez, e nao toca as duas bolas da origem
const Y=a(Q,lv,(-1-Q[1])/lv[1]);const o=Q,bb=d(o,lv),disc=bb*bb-(d(o,o)-1);
console.log('acerto na bola',H.map(x=>+x.toFixed(5)),'cos luz',cos.toFixed(5),'brilho',sp.toExponential(2),'bola da origem no caminho?',disc>0&&-bb+Math.sqrt(disc)>0,'t da luz',Math.hypot(...a(L,Q,-1)).toFixed(3));
const cs=lv[1],r0=(.5/2.5)**2,F=r0+(1-r0)*(1-cs)**5;
for(const [n,k,livro] of [['sem borda',.5,.93642],['com borda',.5*(1-F),.93391]]){
 const extra=(.9*cos*1+sp)*k; // vermelho da bola que a luz filtrada acrescenta
 const ci2=s,sch=r0+(1-r0)*(1-ci2)**5; // schlick visto pelo olho: n1 1, n2 1.5, cos 45 graus
 const peso=n==='sem borda'?.5:.5*(1-sch);
 console.log(n,'passa',k.toFixed(6),'acrescimo',(extra*peso).toFixed(6),'novo vermelho',(livro+extra*peso).toFixed(5));}
