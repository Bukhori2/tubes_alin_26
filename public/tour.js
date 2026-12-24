// Disposable world for exploring the new areas without touching a saved session.
export function startTour(engine,clearMask){
  const bar=document.createElement('div');
  bar.id='tour';
  bar.innerHTML='<span>Tur tanpa simpan</span>';
  const state=JSON.parse(engine.save_json());
  const field=JSON.parse(engine.field_info());
  const locations=[
    ['Taman Kenangan',-12,18],['Pusat desa',0,0],['Ladang',42,37],
    ['Pondok pemain',40,-30],['Portal Abyss',-96,24],['Jembatan',-36,-8],
    ['Kamp Jamur',-130,68],['Kebun Apel',118,86],
    ...field.sites.map(([name,_,x,z])=>[name,x,z])
  ];
  const layers=['Root Hollow','Crystal Depths','Ember Vault','Frost Crypt','Shadow Below'];
  for(let i=0;i<5;i++){
    engine.load_json(JSON.stringify({...state,in_abyss:true,depth:i}));
    for(const [name,x,z] of JSON.parse(engine.landscape_json()).stops)
      locations.push([layers[i]+' · '+name,x,z+1,i+1]);
  }
  const cast=JSON.parse(engine.character_list());
  const peopleStart=locations.length;
  cast.people.forEach(([name,d],i)=>locations.push(['NPC · '+name,0,0,d,i,false]));
  const beastsStart=locations.length;
  cast.creatures.forEach((name,i)=>locations.push([(i===3?'Penjaga':'Lawan')+' · '+name,0,0,Math.floor(i/4),i,true]));
  function control(label,items){
    const select=document.createElement('select');
    select.setAttribute('aria-label',label);
    items.forEach(t=>select.add(new Option(t)));
    bar.append(select);
    select.onchange=()=>{select.blur();apply(select);};
    return select;
  }
  const places=control('Lokasi tur',locations.map(p=>p[0]));
  const groups=[[0,peopleStart,'Tempat'],[peopleStart,beastsStart,'Warga'],[beastsStart,locations.length,'Makhluk']];
  const options=Array.from(places.options);
  for(const [start,end,label] of groups){
    const group=document.createElement('optgroup');
    group.label=label;
    group.append(...options.slice(start,end));
    places.append(group);
  }
  const target=new URLSearchParams(location.search).get('karakter');
  const match=locations.findIndex(([name])=>name.split(' · ').includes(target));
  places.selectedIndex=match>=0?match:0;
  const skies=control('Cuaca permukaan',['Cerah','Hujan','Hujan petir','Salju','Berangin']);
  const time=control('Jam dunia',['Pilih jam','06:00','10:00','12:00','17:00','18:00','21:00','00:00']);
  time.selectedIndex=2;time.options[0].disabled=true;
  function apply(which){
    clearMask();
    const [_,x,z,d=0,index,monster]=locations[places.selectedIndex];
    const live=JSON.parse(engine.save_json());
    const moving=!which||which===places;
    const save=moving ? {...state,px:x,pz:z,depth:Math.max(0,d-1),in_abyss:d>0,bridge_open:true,crystal:18}:live;
    if(moving)save.expedition={...state.expedition,clinic:true};
    save.weather=which===skies?skies.selectedIndex:live.weather;
    save.time_of_day=which===time||!which?parseInt(time.value,10)/24:live.time_of_day;

    engine.load_json(JSON.stringify(save));
    if(moving && index!==undefined)engine.preview_character(index,monster);
    skies.disabled=save.in_abyss||!!save.expedition.visit;
    skies.selectedIndex=save.weather;
  }
  document.body.append(bar);
  apply(null);
  setInterval(()=>{
    const field=JSON.parse(engine.field_info());
    skies.disabled=field.abyss||!!field.room;
    const [, ,sky,clock]=engine.get_clock_label().split(' · ');
    if(document.activeElement!==skies)skies.value=sky;
    if(document.activeElement!==time){
      time.options[0].text='Jam '+clock;
      time.selectedIndex=0;
    }
  },1000);
}
