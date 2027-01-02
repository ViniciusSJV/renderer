const fs=require('fs'),path=require('path'),{spawn}=require('child_process'),S=process.argv[2];
const sh='src/shadow.rs',w='src/world.rs',g='src/groups.rs',i='src/intersection.rs',o='src/object.rs',b='src/obj.rs';
const P=[
['0 sem erro',w,'',''],
['para nos subgrupos no 1o vidro',g,'            subgroup.filter(local_ray, limit, to_group, shadow);\n            if shadow.is_dark() {','            subgroup.filter(local_ray, limit, to_group, shadow);\n            if shadow.left != crate::color::Color::white() {'],
['para no 1o grupo com vidro',w,'            if shadow.is_dark() {\n                break;','            if shadow.left != Color::white() {\n                break;'],
['ignora a transparencia',sh,'material.transparency.min(1.)','1.'],
['raiz da transparencia',sh,'material.transparency.min(1.)','material.transparency.min(1.).sqrt()'],
['quadrado da transparencia',sh,'material.transparency.min(1.)','material.transparency.min(1.).powi(2)'],
['brilho sem filtro','src/materials.rs','specular * left','specular'],
['t > 1e-7',i,'t > 0. && t < limit','t > 1e-7 && t < limit'],
['caixa sem folga do lado do ponto',g,'leave < -slack','leave < 0.'],
['folga 1e-12',g,'1e-6 * (1. + limit)','1e-12'],
['parede de dentro acesa',w,'comps.leaving && comps.object.is_glass()','false'],
['parede de dentro sempre escura',w,'if behind {','if behind || inner_wall {'],
['NaN depois do vidro calado',sh,'if !Hit::blocks(t, self.limit, dark) || dark','if !Hit::blocks(t, self.limit, self.left != Color::white()) || dark'],
['espelho nao troca vertices',b,'material.transparency > 0. && transform.determinant() < 0.','false'],
['borda no espaco do grupo',sh,'if let Some(inverse) = to_group','if let Some(inverse) = to_group.filter(|_| false)'],
['grupos aninhados: so o de dentro',g,'inverse * *outer','inverse'],
['desenho ignorado',sh,'material.pattern.map_or','material.pattern.filter(|_| false).map_or'],
['indice invalido aceito','src/materials.rs','index.is_finite() && index > 0.','true'],
['cor NaN aceita','src/materials.rs','!(color.red + color.green + color.blue).is_nan()','true'],
['cor sem limite',sh,'color.clamp(0., 1.)','color'],
['dentro pela normal, na malha',i,'comps.leaving = !self.entering;',''],
['malha sem numero',w,'hit.body = i + 1','hit.body = 1'],
['lado medido com o raio do grupo',o,'ray.to_local(face.transform).direction','ray.direction'],
['lado trocado',o,'.dot(face.normal) > 0.','.dot(face.normal) < 0.'],
['n1 sempre o do proprio vidro',i,'mesh && !enters && open.is_none()','mesh && !enters'],
['R2 de volta: cada triangulo um corpo',i,'=> a.material == b.material','=> a == b'],
['material ignorado no corpo',i,'=> a.material == b.material','=> true || a == b'],
['conta vidro so pelo primeiro t',sh,'self.left * self.passes','self.passes'],
['numero invalido so na sombra',i,'        self.object.material().check_glass();\n',''],
['transparencia invalida aceita','src/materials.rs','clear.is_finite() && clear >= 0.','true'],
['parse_obj nao avisa',b,'    warn_face_order(&vertices, &order, material);\n    triangles\n','    triangles\n'],
['malha suave nao avisa',b,'collect();\n    warn_face_order(&vertices, &order, material);','collect();\n    let _ = &order;'],
['avisa tambem no opaco',b,'    if material.transparency > 0. {\n        let order','    if true {\n        let order'],
['folha sem limite de volume',b,'volume < -1e-3 * area.powf(1.5)','volume <= 0.'],
['vao da garrafa acusado',b,'if boxes.iter().any','if false && boxes.iter().any'],
['formas iguais, um corpo',i,'(a, b) => std::ptr::eq(a, b)','(a, b) => a == b'],
['desenho no ponto do grupo',sh,'self.ray.position(t)','ray.position(t)'],
['transparencia conferida depois de is_glass',sh,'object.material().check_glass();','if object.is_glass() { object.material().check_glass(); }'],
['desenho NaN aceito',sh,'!(color.red + color.green + color.blue).is_nan()','true'],
];
// segundo argumento: pasta do codigo, p4a (so a R2) ou p4b (tudo). Terceiro: so os erros que comecam assim.
const CODE=process.argv[3]||'p4b';
if(process.argv[4]){const k=process.argv[4].split(',');P.splice(0,P.length,...P.filter(x=>k.some(y=>x[0].startsWith(y))))}
let n=0,out=[];const one=async k=>{const[name,f,a,c]=P[k],d=path.join(S,'pl-'+CODE,''+k);fs.rmSync(d,{recursive:true,force:true});fs.mkdirSync(d,{recursive:true});
for(const x of['src','tests','caps','Cargo.toml','Cargo.lock','teapot.obj','suzanne.obj','suzanne-suave.obj','tools'])fs.cpSync(path.join(S,CODE,x),path.join(d,x),{recursive:true});
if(a){let s=fs.readFileSync(path.join(d,f),'utf8').replace(/\r\n/g,'\n');if(s.split(a).length!==2){out[k]=name+': TROCA NAO ACHADA '+(s.split(a).length-1);return}fs.writeFileSync(path.join(d,f),s.replace(a,()=>c))}
const log=await new Promise(r=>{let t='';const p=spawn('cargo',['test','--locked','--no-fail-fast','--lib','--tests','-j','4'],{cwd:d,env:{...process.env,RUST_TEST_THREADS:'4'}});p.stdout.on('data',x=>t+=x);p.stderr.on('data',x=>t+=x);p.on('close',()=>r(t))});
const fail=[...new Set([...log.matchAll(/^test (\S+) \.\.\. FAILED/gm)].map(m=>m[1].split('::').pop()))];const tot=[...log.matchAll(/^test result.*?(\d+) passed/gm)].reduce((s,m)=>s+ +m[1],0);
out[k]=`${name}: ${/Compiling renderer/.test(log)?'':'NAO COMPILOU '}${tot} passam; caem ${fail.length}: ${fail.join(', ')}${/error(\[|: could not compile)/.test(log)?' ERRO DE COMPILACAO '+log.match(/error.*/)[0]:''}`;
fs.rmSync(path.join(d,'target'),{recursive:true,force:true})};
(async()=>{await Promise.all([...Array(6)].map(async()=>{while(n<P.length)await one(n++)}));console.log(out.join('\n'))})();
