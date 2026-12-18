# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the actual shared TNC picker in headless Chrome without a radio."""
import shutil
from playwright.sync_api import sync_playwright
from pathlib import Path

web = Path(__file__).resolve().parents[1] / "crates/upr-runtime/web"
html = """<!doctype html><meta charset=utf-8>
<style>""" + (web / "app.css").read_text(encoding="utf-8") + """</style>
<div class="panel-content settings-form"><div id="card" class="interface-form"><div class="form-grid"><label><span></span><input id="endpoint">
<select class="if-device-select" id="devices"></select></label><label><input class="if-baud"></label></div></div></div>
<script>""" + (web / "tnc.js").read_text(encoding="utf-8") + """
const state={catalog:""" + (web / "lang/en.json").read_text(encoding="utf-8") + """};
const pl=""" + (web / "lang/pl.json").read_text(encoding="utf-8") + """;
const node=(tag,cls='',text='')=>Object.assign(document.createElement(tag),{className:cls,textContent:text});
function check(ok,msg){if(!ok)throw Error(msg);}
let next, stopped=0;
window.setTimeout=callback=>{next=callback;return 1;};
let results=[{device:'A',name:'Radio'},{device:'B'}];
async function request(path,{body}={}){
  if(path==='ble/inspect'){
    check(stopped===1,'inspect before stop');
    check(body.target==='B','wrong target');
    return [{service:ferriteService,characteristic:ferriteData,notify:true,fast:true}];
  }
  check(path==='ble/scan','unexpected request');
  if(body.operation==='stop'){stopped++;return [];}
  if(!results)throw Error('adapter unavailable');
  return results;
}
(async()=>{
  setupTnc(card,{value:'ble'},endpoint,devices);
  const scan=card.querySelector('button'), status=card.querySelector('.tnc-status');
  const count=card.querySelector('.ble-count');
  check(scan.parentNode===devices.closest('label').parentNode && !devices.closest('label').contains(scan),'separate button');
  check(devices.options[0].text===tncText('choose') && count.textContent.endsWith('0'),'initial');
  const button=scan.getBoundingClientRect(), list=devices.getBoundingClientRect();
  check(button.width>0 && list.width>0 && button.left>=list.right &&
        Math.abs(button.bottom-list.bottom)<2 && count.getBoundingClientRect().top>=list.bottom,'picker layout');
  const pending=scan.onclick();
  check(count.textContent.includes(tncText('scanning')),'scan status');
  await pending;
  check(!devices.disabled && devices.options.length===3,'dropdown');
  state.catalog=pl;
  card.tnc.sync();
  check(devices.options[2].text.includes('bez nazwy') && scan.textContent===pl['tnc.stopScan'],'locale');
  const option=devices.options[2];
  results=[{device:'B',name:'Ferrite'},{device:'C'}];
  await next();
  check(devices.options.length===4 && option===devices.options[2] && option.text.includes('Ferrite'),'live update');
  check(count.textContent.endsWith('3'),'count');
  devices.value='B';
  await devices.onchange();
  check(count.textContent.endsWith('3') && readGatt(endpoint.value).device==='B' && status.textContent===pl['tnc.ferrite'],'GATT');
  results=[];
  await scan.onclick();
  check(count.textContent.endsWith('0') && !devices.disabled,'empty');
  await scan.onclick();
  check(stopped===2 && count.textContent.includes(pl['tnc.stopped']),'manual stop');
  await scan.onclick();
  window.dispatchEvent(new Event('pagehide'));
  await next();
  check(stopped===3 && scan.getAttribute('aria-pressed')==='false','exit');

  results=null;
  await scan.onclick();
  check(count.textContent.endsWith('0') && status.textContent.includes('adapter unavailable') && !scan.disabled,'diagnostic');
  card.append(node('div','interface-body'));
  setupProxy(card,{},0);
  check(!card.proxyLine('VHF').length,'proxy off by default');
  card.querySelector('.proxy-proxy').click();
  check(card.proxyLine('VHF')[0]==='proxy_VHF=8100','loopback');
  card.querySelector('.proxy-lan').click();
  card.querySelector('.proxy-address').value='192.168.1.42';
  validateProxies([card]);
  check(card.proxyLine('VHF')[0]==='proxy_VHF=8100,192.168.1.42','explicit LAN');
  card.querySelector('.proxy-lan').click();
  check(card.proxyLine('VHF')[0]==='proxy_VHF=8100','disable LAN');
  document.body.textContent='PASS';
})().catch(e=>document.body.textContent=e.stack);
</script>"""
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("google-chrome") or shutil.which("chromium"))
    page = browser.new_page()
    page.set_content(html)
    result = page.locator("body").inner_text()
    browser.close()
    if result != "PASS":
        raise SystemExit(result or "Picker test did not complete")
