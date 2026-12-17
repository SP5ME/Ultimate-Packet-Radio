// SPDX-License-Identifier: GPL-3.0-only
'use strict';
// One controller per interface. Network probes never save or reconnect a TNC.
function tncText(key){return state.catalog['tnc.'+key] || key;}
function encodeGatt(profile){
  return 'gatt:'+Array.from(new TextEncoder().encode(JSON.stringify(profile)),
    b=>b.toString(16).padStart(2,'0')).join('');
}
function readGatt(value){
  if(!/^gatt:(?:[0-9a-f]{2}){1,4096}$/i.test(value))return null;
  try{
    const bytes=Uint8Array.from(value.slice(5).match(/../g),b=>parseInt(b,16));
    const p=JSON.parse(new TextDecoder().decode(bytes));
    return p.device && p.service && p.rx && p.tx ? p : null;
  }catch{return null;}
}
function endpointLabelText(value){
  const profile=readGatt(value);
  return profile ? profile.device : value;
}
const ferriteService='0000ffe0-0000-1000-8000-00805f9b34fb';
const ferriteData='0000ffe1-0000-1000-8000-00805f9b34fb';
function kissProfiles(chars){
  const choices=[];
  for(const rx of chars.filter(c=>c.notify)){
    for(const tx of chars.filter(c=>c.service===rx.service && (c.fast||c.write))){
      if([rx,tx].some(c=>chars.filter(x=>x.service===c.service && x.characteristic===c.characteristic).length!==1))continue;
      choices.push({rx,tx});
      if(choices.length===128)return choices;
    }
  }
  return choices;
}
function isFerrite({rx,tx}){
  return rx.service===ferriteService && rx.characteristic===ferriteData && tx.characteristic===ferriteData && tx.fast;
}
function isNordic({rx,tx}){
  const uuid=n=>'6e40000'+n+'-b5a3-f393-e0a9-e50e24dcca9e';
  return rx.service===uuid(1) && rx.characteristic===uuid(3) && tx.characteristic===uuid(2);
}
function syncInterfaceTransport(card){card.tnc?.sync();}
function setupTnc(card,transport,endpoint,devices){
  const label=endpoint.closest('label'),caption=label.querySelector('span');
  const baud=card.querySelector('.if-baud').closest('label');
  const panel=node('div','tnc-picker'),bar=node('div','tnc-actions');
  const action=node('button','text-button'),status=node('span','tnc-status');
  action.type='button';
  status.setAttribute('role','status');
  bar.append(action,status);
  const list=node('div','tnc-devices'),advanced=node('details','tnc-profile');
  panel.append(bar,list,advanced);
  card.querySelector('.form-grid').after(panel);
  const saved={tcp:'',serial:'',ble:''};
  let mode=transport.value, generation=0, selected='';
  saved[mode]=endpoint.value;
  const say=key=>{status.textContent=tncText(key);};
  function showDevice(){
    const profile=readGatt(endpoint.value);
    devices.replaceChildren(new Option(selected||profile?.device||endpoint.value||tncText('select'), ''));
    devices.disabled=true;
  }
  function configure(device,chars){
    const choices=kissProfiles(chars);
    let known=choices.findIndex(isFerrite);
    if(known<0)known=choices.findIndex(isNordic);
    advanced.replaceChildren();
    if(!choices.length){say('noGatt');return;}
    const summary=node('summary','',tncText('advanced'));
    const controls=node('div','form-grid');
    advanced.append(summary,controls);
    function control(key,input){
      const wrap=node('label');
      wrap.append(node('span','',tncText(key)),input);
      controls.append(wrap);
      return input;
    }
    const route=control('route',node('select','tnc-route'));
    route.add(new Option(tncText('select'),''));
    choices.forEach(({rx,tx},i)=>route.add(new Option(isFerrite(choices[i])?'Ferrite · FFE0 / FFE1':
      isNordic(choices[i])?'Nordic UART':rx.service+' · RX '+rx.characteristic+' · TX '+tx.characteristic,String(i))));
    const response=control('write',node('select'));
    function number(key,min,max,value){
      const input=control(key,node('input'));
      Object.assign(input,{type:'number',min,max,value});
      return input;
    }
    const chunk=number('chunk',1,512,20),interval=number('interval',0,1000,25);
    function update(){
      endpoint.value='';
      if(!route.value || !chunk.value || !interval.value || !chunk.checkValidity() || !interval.checkValidity()){
        say('custom');return;
      }
      const {rx,tx}=choices[Number(route.value)];
      endpoint.value=encodeGatt({device:device.device,service:rx.service,rx:rx.characteristic,tx:tx.characteristic,
        response:response.value==='ack',pair:false,chunk:Number(chunk.value),interval_ms:Number(interval.value)});
      say(isFerrite({rx,tx})?'ferrite':'ready');
    }
    function choose(){
      response.replaceChildren();
      if(route.value){
        const {tx}=choices[Number(route.value)];
        if(tx.fast)response.add(new Option(tncText('fast'),'fast'));
        if(tx.write)response.add(new Option(tncText('ack'),'ack'));
      }
      update();
    }
    route.onchange=choose;
    response.onchange=chunk.oninput=interval.oninput=update;
    advanced.hidden=false;
    advanced.open=known<0;
    route.value=known<0?'':String(known);
    choose();
  }
  async function run(key,work){
    const ticket=++generation;
    action.disabled=true;
    say(key);
    try{
      const apply=await work();
      if(generation===ticket && card.isConnected)apply();
    }catch{
      if(generation===ticket)say(mode==='tcp'?'tcpFailed':mode==='ble'?'bleFailed':'serialFailed');
    }finally{if(generation===ticket)action.disabled=false;}
  }
  function inspect(device){
    list.replaceChildren();
    advanced.hidden=true;
    endpoint.value='';
    selected=[device.name,device.device].filter(Boolean).join(' · ');
    showDevice();
    run('reading',async()=>{
      const chars=await request('ble/inspect',{body:{target:device.device}});
      return ()=>configure(device,chars);
    });
  }
  function scan(){
    list.replaceChildren();
    run('searching',async()=>{
      const found=await request('ble/scan');
      return ()=>{
        say(found.length?'choose':'empty');
        for(const device of found){
          const button=node('button','text-button');
          button.type='button';
          button.append(node('strong','',device.name||tncText('unnamed')),node('small','',device.device));
          button.onclick=()=>inspect(device);
          list.append(button);
        }
      };
    });
  }
  function refresh(){
    run('searching',async()=>{
      const ports=await request('serial/ports');
      return ()=>{
        const current=endpoint.value;
        devices.replaceChildren(new Option(tncText('select'),''));
        for(const port of ports)devices.add(new Option(port,port));
        if(current && !ports.includes(current))devices.add(new Option(current+' · '+tncText('offline'),current));
        devices.value=current;
        devices.disabled=false;
        say(ports.length?'choose':'empty');
      };
    });
  }
  function test(){
    const target=endpoint.value.trim();
    if(!/^.+:[0-9]{1,5}$/.test(target)){say('tcpFailed');return;}
    run('testing',async()=>{
      await request('tcp/test',{body:{target}});
      return ()=>say('tcpOk');
    });
  }
  function sync(){
    const changed=mode!==transport.value;
    if(changed){
      generation++;
      saved[mode]=endpoint.value;
      mode=transport.value;
      endpoint.value=saved[mode];
      status.textContent='';
      action.disabled=false;
      list.replaceChildren();
    }
    endpoint.hidden=mode!=='tcp';
    devices.hidden=mode==='tcp';
    baud.hidden=mode!=='serial';
    advanced.hidden=mode!=='ble'||!advanced.children.length;
    caption.textContent=tncText(mode);
    endpoint.placeholder='127.0.0.1:8001';
    devices.setAttribute('aria-label',caption.textContent);
    card.classList.toggle('serial-transport',mode==='serial');
    card.classList.toggle('tcp-transport',mode==='tcp');
    action.textContent=tncText({tcp:'test',serial:'refresh',ble:'scan'}[mode]);
    action.onclick={tcp:test,serial:refresh,ble:scan}[mode];
    if(mode==='ble')showDevice();
    if(mode==='serial' && (changed||!devices.options.length))refresh();
  }
  endpoint.oninput=()=>{generation++;action.disabled=false;status.textContent='';};
  card.tnc={sync};
  sync();
}
