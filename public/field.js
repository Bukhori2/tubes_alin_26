const el = (id) => document.getElementById(id);
export function setupJournal(getEngine,onOpen){
  const book=el('field-book'), atlas=el('atlas'), ctx=atlas.getContext('2d');
  let state, points=[];
  const info=()=>JSON.parse(getEngine().field_info());
  function map(){
    const {limit,abyss,face,x,z,marker}=state, unit=420/(2*limit+8), pos=n=>210+n*unit;
    ctx.fillStyle=abyss?'#3d354d':'#47654f';ctx.fillRect(0,0,420,420);
    const rect=(x,z,w,h,color)=>{ctx.fillStyle=color;ctx.fillRect(pos(x-w),pos(z-h),2*w*unit,2*h*unit);};
    if(abyss){rect(0,0,2.4,limit,'#695668');const end=state.abyssSites[3][0];rect(end/2,state.abyssSites[2][1],end/2,1,'#695668');}
    else{
      state.roads.forEach(r=>rect(...r,'#ad946f'));rect(state.river[0],0,state.river[1],limit,'#5092ae');
      if(state.bridge)rect(state.river[0],state.river[2],state.river[1]+0.6,1.2,'#e5bf8e');
    }
    if(abyss){
      ctx.strokeStyle='#918295';ctx.lineWidth=3;
      for(const route of [...state.layout.paths,state.layout.link]){
        ctx.beginPath();route.forEach(([a,b],i)=>ctx[i?'lineTo':'moveTo'](pos(a),pos(b)));ctx.stroke();
      }
    }
    ctx.font='bold 13px system-ui';ctx.textBaseline='middle';
    points.forEach(([name,px,pz],i)=>{
      const xx=pos(px), yy=pos(pz);
      if(state.layout.stops.some(([t])=>t===name)){
        ctx.fillStyle='#99f5d4';ctx.fillRect(xx-3,yy-3,6,6);
        const tag=abyss?name:String(i+1);
        ctx.fillText(tag, Math.min(xx+5,414-ctx.measureText(tag).width),yy+11);
        return;
      }
      if(!abyss && i>=13){
        ctx.fillStyle='#ffead1';
        ctx.fillRect(xx-1.5,yy-1.5,3,3);
        return;
      }
      ctx.fillStyle='#f7d18d';ctx.fillRect(xx-3,yy-3,6,6);
      const label=abyss?name:String(i+1);
      ctx.fillText(label,xx+5,yy-6);
    });
    if(marker && marker[0]===abyss){ctx.strokeStyle='#fff';ctx.lineWidth=2;ctx.save();ctx.translate(pos(marker[1]),pos(marker[2]));ctx.rotate(Math.PI/4);ctx.strokeRect(-5,-5,10,10);ctx.restore();}
    ctx.save();ctx.translate(pos(x),pos(z));ctx.rotate(Math.atan2(face.y,face.x));ctx.beginPath();ctx.moveTo(9,0);ctx.lineTo(-5,-5);ctx.lineTo(-3,0);ctx.lineTo(-5,5);ctx.closePath();ctx.fillStyle='white';ctx.fill();ctx.strokeStyle='#172426';ctx.stroke();ctx.restore();
  }
  function vectors(){
    const axis=el('axis').selectedIndex, n=Number(el('scale').value), turns=el('turn').selectedIndex;
    let x=axis?0:2*n, y=axis?n:0;if(el('reflect').checked)x=-x;
    for(let i=0;i<turns;i++)[x,y]=[-y,x];
    const c=el('vectors').getContext('2d');
    c.fillStyle='#252635';c.fillRect(0,0,210,160);
    function line(x0,y0,x1,y1,color,width){c.beginPath();c.moveTo(x0,y0);c.lineTo(x1,y1);c.strokeStyle=color;c.lineWidth=width;c.stroke();}
    line(8,80,202,80,'#66647c',1);line(105,5,105,156,'#66647c',1);
    line(105,80,105+state.target.x*16,80-state.target.y*16,'#d4abfa',7);
    line(105,80,105+x*16,80-y*16,'#72ebcc',2);
    el('vector-result').textContent='Hasil ('+x+', '+y+') · Sasaran ('+state.target.x+', '+state.target.y+')';
    return x===state.target.x && y===state.target.y;
  }
  function refresh(){
    state=info();state.layout=JSON.parse(getEngine().landscape_json());const npcs=JSON.parse(getEngine().get_npcs_json());
    points=state.abyss?['Pulang','Altar','Prisma','Gerbang'].map((name,i)=>[name,...state.abyssSites[i]]):
      [...state.sites.map(s=>[s[0],s[2],s[3]]),['Portal Abyss',...state.portal],['Kebun',...state.farm],['Jembatan',state.river[0],state.river[2]]];
    points.push(...npcs.map(n=>[n.name,n.x,n.z]));
    points.push(...state.layout.stops, ...JSON.parse(getEngine().wildlife_json()));
    if(!state.abyss){
      for(const [name,x,z] of JSON.parse(getEngine().entrances_json())){
        points.push([name+' ('+x+', '+z+')',x,z]);
      }
    }
    el('map-title').textContent=state.room || (state.abyss?'Peta Abyss':'Peta desa');
    el('door-hint').hidden=state.abyss;
    el('contract').textContent=state.contract+(!state.bridge && !state.abyss?' Jembatan: susun basis di tepi timur sungai untuk mencapai portal.':'');
    const select=el('landmark'),previous=select.selectedIndex;select.replaceChildren();
    points.forEach(([name],i)=>select.add(new Option((i+1)+' · '+name,i)));select.selectedIndex=Math.max(0,previous);
    const districts=el('districts');districts.replaceChildren();el('region-title').textContent=state.abyss?'Aturan lapisan':'Permukiman dan perjalanan cepat';
    if(state.abyss){districts.textContent=state.rule+'. Altar: 3 kristal untuk gelombang, lalu boss. Kalah mengembalikanmu ke desa. Prisma timur: 3 kristal dan gerbang pintas ke altar per lapisan. Panah menandai penyeruduk, wajik menandai penembak, perisai menandai penjaga. Serang penjaga saat simbolnya menjadi garis.';}
    else{
      state.sites.forEach(([name,service],i)=>{
        const p=document.createElement('p');p.textContent=(i+1)+'. '+name+' · '+service;districts.append(p);
        const b=document.createElement('button');b.textContent=state.visited[i]?'Pergi ke '+name:'Kunjungi untuk membuka';b.disabled=!!state.room || !state.visited[i];
        b.onclick=()=>{if(getEngine().travel(i)){book.close();}else el('book-feedback').textContent=getEngine().get_toast();};districts.append(b);
      });
      const p=document.createElement('p');p.textContent='Mira: kebun saat malam, kios saat siang. Toran: Bengkel Utara saat malam, pondok saat siang. Pilih nama di daftar penanda untuk melihat posisi mereka. Jelly untuk crafting diperoleh dari slime, kristal dari prisma, dan gandum dari kebun.';districts.append(p);
    }
    el('farming').hidden=state.abyss;el('crop').selectedIndex=state.crop;
    el('prism-panel').hidden=!state.nearPrism;
    if(state.nearPrism){el('prism-instruction').textContent='Proyeksikan (2,1) ke sebuah sumbu. Refleksi, putar, lalu ubah skala sampai hasil mencapai sasaran ungu.';vectors();}
    map();
  }
  const open=()=>{if(!getEngine())return;if(book.open){book.close();return;}onOpen();refresh();el('book-feedback').textContent='';book.showModal();};
  el('book-open').onclick=open;el('book-close').onclick=()=>book.close();
  const mark=(x,z)=>{getEngine().mark(x,z);state=info();map();};
  atlas.onclick=e=>{const box=atlas.getBoundingClientRect();const toWorld=v=>(v-.5)*(2*state.limit+8);mark(toWorld((e.clientX-box.left)/box.width),toWorld((e.clientY-box.top)/box.height));};
  el('set-marker').onclick=()=>{const [,x,z]=points[el('landmark').selectedIndex];mark(x,z);};
  el('clear-marker').onclick=()=>mark(NaN,NaN);
  el('crop').onchange=()=>getEngine().choose_crop(el('crop').selectedIndex);
  ['axis','turn','scale','reflect'].forEach(id=>el(id).onchange=vectors);
  el('prism-reset').onclick=()=>{['axis','turn','scale'].forEach(id=>el(id).selectedIndex=0);el('reflect').checked=false;vectors();};
  el('align').onclick=()=>{getEngine().align_prism(el('axis').selectedIndex,el('turn').selectedIndex,el('reflect').checked,Number(el('scale').value));el('book-feedback').textContent=getEngine().get_toast();refresh();};
  return {open,book};
}
