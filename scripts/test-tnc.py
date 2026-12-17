# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the actual shared TNC picker in headless Chrome without a radio."""
import shutil
from playwright.sync_api import sync_playwright
from pathlib import Path

web = Path(__file__).resolve().parents[1] / "crates/upr-runtime/web"
html = """<!doctype html><meta charset=utf-8>
<div id="card"><div class="form-grid"><label><span></span><input id="endpoint">
<select id="devices"></select></label><label><input class="if-baud"></label></div></div>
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
  const pending=scan.onclick();
  check(status.textContent.includes(tncText('scanning')),'scan status');
  await pending;
  check(!devices.disabled && devices.options.length===3,'dropdown');
  state.catalog=pl;
  card.tnc.sync();
  check(devices.options[2].text.includes('bez nazwy') && scan.textContent===pl['tnc.stopScan'],'locale');
  const option=devices.options[2];
  results=[{device:'B',name:'Ferrite'},{device:'C'}];
  await next();
  check(devices.options.length===4 && option===devices.options[2] && option.text.includes('Ferrite'),'live update');
  check(status.textContent.endsWith('3'),'count');
  devices.value='B';
  await devices.onchange();
  check(readGatt(endpoint.value).device==='B' && status.textContent===pl['tnc.ferrite'],'GATT');
  results=[];
  await scan.onclick();
  check(status.textContent.endsWith('0') && !devices.disabled,'empty');
  await scan.onclick();
  check(stopped===2 && status.textContent.includes(pl['tnc.stopped']),'manual stop');
  await scan.onclick();
  window.dispatchEvent(new Event('pagehide'));
  await next();
  check(stopped===3 && scan.getAttribute('aria-pressed')==='false','exit');

  results=null;
  await scan.onclick();
  check(status.textContent.includes('adapter unavailable') && !scan.disabled,'diagnostic');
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
