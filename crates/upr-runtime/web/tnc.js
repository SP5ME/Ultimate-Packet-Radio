// SPDX-License-Identifier: GPL-3.0-only
'use strict';
// One controller per interface. Network probes never save or reconnect a TNC.
const serialBaudRates = [1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200];
function fillBaudSelect(select, value) {
  for (const rate of serialBaudRates) select.add(new Option(String(rate), String(rate)));
  select.value = String(value || 9600);
}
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
let stopActiveScan=null;
window.addEventListener('pagehide',()=>stopActiveScan?.());
function setupTnc(card,transport,endpoint,devices){
  const label=endpoint.closest('label'),caption=label.querySelector('span');
  const baud=card.querySelector('.if-baud').closest('label');
  const panel=node('div','tnc-picker'),bar=node('div','tnc-actions');
  const action=node('button','text-button'),status=node('span','tnc-status');
  action.type='button';
  status.setAttribute('role','status');
  bar.append(action,status);
  const picker=node('div','ble-picker'),counter=node('div','ble-count');
  counter.setAttribute('role','status');
  function placeControls(){
    if(mode==='ble' && !picker.contains(label)){
      label.before(picker);
      picker.append(label,action,counter,status);
      action.className='primary ble-toggle';
      bar.hidden=true;
    }else if(mode!=='ble' && picker.contains(label)){
      picker.replaceWith(label);
      bar.append(action,status);
      action.className='text-button';
      bar.hidden=false;
    }
  }
  const advanced=node('details','tnc-profile');
  panel.append(bar,advanced);
  card.querySelector('.form-grid').after(panel);
  const saved={tcp:'',serial:'',ble:''};
  let mode=transport.value, generation=0, selected='', found=[], message='', detail='';
  let session=null;
  saved[mode]=endpoint.value;
  function say(key,error=''){
    message=key;
    detail=error;
    status.textContent=[key && tncText(key),error].filter(Boolean).join(' ');
    if(mode==='ble'){
      counter.textContent=tncText(session?'scanning':'stopped')+' · '+tncText('count')+' '+found.length;
      if(key==='scanning'||key==='stopped')status.textContent='';
    }
  }
  function showDevice(){
    const current=selected||readGatt(endpoint.value)?.device||endpoint.value;
    const hint=new Option(tncText('choose'),'');
    hint.disabled=true;
    devices.replaceChildren(hint);
    if(current && !found.some(d=>d.device===current))devices.add(new Option(current,current));
    for(const d of found)devices.add(new Option((d.name||tncText('unnamed'))+' · '+d.device,d.device));
    devices.value=current;
    devices.disabled=action.disabled;
    devices.onchange=()=>{
      const device=found.find(d=>d.device===devices.value);
      if(device)return inspect(device);
    };
  }
  function localize(element,key){
    element.dataset.tncKey=key;
    element.textContent=tncText(key);
    return element;
  }
  function configure(device,chars){
    const choices=kissProfiles(chars);
    let known=choices.findIndex(isFerrite);
    if(known<0)known=choices.findIndex(isNordic);
    advanced.replaceChildren();
    if(!choices.length){say('noGatt');return;}
    const summary=localize(node('summary'),'advanced');
    const controls=node('div','form-grid');
    advanced.append(summary,controls);
    function control(key,input){
      const wrap=node('label');
      wrap.append(localize(node('span'),key),input);
      controls.append(wrap);
      return input;
    }
    const route=control('route',node('select','tnc-route'));
    route.add(localize(new Option('',''),'select'));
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
        if(tx.fast)response.add(localize(new Option('','fast'),'fast'));
        if(tx.write)response.add(localize(new Option('','ack'),'ack'));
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
    if(mode==='ble')devices.disabled=true;
    say(key);
    try{
      const apply=await work();
      if(generation===ticket && card.isConnected)apply();
    }catch(error){
      if(generation!==ticket)return;
      if(mode==='ble' && key==='reading'){selected='';devices.value='';}
      say(mode==='tcp'?'tcpFailed':mode==='ble'?'bleFailed':'serialFailed',mode==='ble'?error.message:'');
    }finally{
      if(generation===ticket){
        action.disabled=false;
        if(mode==='ble')devices.disabled=false;
      }
    }
  }
  function inspect(device){
    const stopped=stopScan();
    advanced.replaceChildren();
    advanced.hidden=true;
    endpoint.value='';
    selected=device.device;
    return run('reading',async()=>{
      await stopped;
      if(mode!=='ble'||!card.isConnected)return ()=>{};
      const chars=await request('ble/inspect',{body:{target:device.device}});
      return ()=>configure(device,chars);
    });
  }
  function scanButton(){
    action.textContent=tncText(session?'stopScan':'scan');
    action.setAttribute('aria-pressed',String(!!session));
  }
  function stopScan(){
    if(!session)return;
    const active=session;
    session=null;
    stopActiveScan=null;
    clearTimeout(active.timer);
    scanButton();
    say('stopped');
    return request('ble/scan',{body:{operation:'stop',target:active.id}}).catch(error=>{
      if(!session && mode==='ble' && message==='stopped')say('bleFailed',error.message);
    });
  }
  function updateDevices(results){
    // Keep existing options in place while the native dropdown is open.
    for(const device of results){
      const previous=found.find(d=>d.device===device.device);
      if(previous && (!device.name||previous.name===device.name))continue;
      if(previous)previous.name=device.name;
      else if(found.length<512)found.push(device);
      else continue;
      const label=(device.name||tncText('unnamed'))+' · '+device.device;
      const option=Array.from(devices.options).find(o=>o.value===device.device);
      if(option)option.text=label;
      else devices.add(new Option(label,device.device));
    }
    if(found.length)devices.options[0].text=tncText('choose');
    say('scanning');
  }
  async function scan(){
    if(session)return stopScan();
    const previous=stopActiveScan?.();
    const id=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('');
    const active={id};
    session=active;
    stopActiveScan=stopScan;
    found=[];
    showDevice();
    scanButton();
    say('scanning');
    async function poll(operation){
      if(session!==active)return;
      if(!card.isConnected||card.closest('[hidden]'))return stopScan();
      try{
        const results=await request('ble/scan',{body:{operation,target:id}});
        if(session!==active)return;
        updateDevices(results);
        active.timer=setTimeout(()=>poll('poll'),1000);
      }catch(error){
        if(session!==active)return;
        stopScan();
        say('bleFailed',error.message);
      }
    }
    if(previous)await previous;
    return poll('start');
  }
  function refresh(){
    run('searching',async()=>{
      const ports=await request('serial/ports');
      return ()=>{
        const current=endpoint.value;
        devices.replaceChildren(localize(new Option('',''),'select'));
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
      stopScan();
      generation++;
      saved[mode]=endpoint.value;
      mode=transport.value;
      endpoint.value=saved[mode];
      say('');
      action.disabled=false;
      devices.replaceChildren();
      devices.onchange=()=>{endpoint.value=devices.value;};
      devices.disabled=false;
    }
    placeControls();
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
    say(message,detail);
    panel.querySelectorAll('[data-tnc-key]').forEach(e=>localize(e,e.dataset.tncKey));
    if(mode==='ble'){
      scanButton();
      showDevice();
      if(!message)say('stopped');
    }else action.removeAttribute('aria-pressed');
    if(mode==='serial' && (changed||!devices.options.length))refresh();
  }
  endpoint.oninput=()=>{generation++;action.disabled=false;say('');};
  card.tnc={sync,stop:stopScan};
  sync();
}

// Each interface exposes its own KISS port 0. No listener until explicitly enabled.
function setupProxy(card,item,index){
  const panel=node('div','tnc-proxy'),fields=node('div','form-grid');
  function field(parent,key,type,value){
    const label=node('label'),input=node('input'),caption=node('span');
    caption.dataset.uprText='tnc.'+key;
    caption.textContent=tncText(key);
    input.className='proxy-'+key;
    input.type=type;
    if(type==='checkbox'){
      input.checked=!!value;
      label.append(input,caption);
    }else{
      input.value=value;
      label.append(caption,input);
    }
    parent.append(label);
    return input;
  }
  const enabled=field(panel,'proxy','checkbox',item.proxyPort);
  const port=field(fields,'listen','number',item.proxyPort||8100+index);
  port.min='1024';
  port.max='65535';
  const network=node('div');
  fields.append(network);
  const lan=field(network,'lan','checkbox',item.proxyLan);
  const ip=field(network,'address','text',item.proxyLan||'');
  const help=node('small','',tncText('warning'));
  help.dataset.uprText='tnc.warning';
  panel.append(fields,help);
  card.querySelector('.interface-body').append(panel);
  function update(){
    fields.hidden=help.hidden=!enabled.checked;
    port.disabled=lan.disabled=!enabled.checked;
    ip.disabled=ip.parentElement.hidden=!enabled.checked||!lan.checked;
  }
  enabled.onchange=lan.onchange=update;
  update();
  card.proxyLine=name=>{
    if(!enabled.checked)return [];
    return ['proxy_'+name+'='+port.value+(lan.checked?','+ip.value.trim():'')];
  };
}
function validateProxies(cards){
  const ports=new Set();
  for(const card of cards){
    const field=key=>card.querySelector('.proxy-'+key);
    if(!field('proxy').checked)continue;
    const port=field('listen'), number=Number(port.value);
    if(!/^\d+$/.test(port.value)||number<1024||number>65535||ports.has(number))
      throw settingsError(tncText('badPort'),port);
    ports.add(number);
    const ip=field('address'),parts=ip.value.trim().split('.');
    if(field('lan').checked && !(parts.length===4 && parts.every(p=>/^(0|[1-9]\d{0,2})$/.test(p)&&Number(p)<256)
      && (parts[0]==='10'||parts[0]==='192'&&parts[1]==='168'||parts[0]==='172'&&parts[1]>=16&&parts[1]<=31)))
      throw settingsError(tncText('badAddress'),ip);
  }
}
function proxySettings(value){
  const [port,ip]=(value||'').split(',');
  return {proxyPort:Number(port),proxyLan:ip};
}
