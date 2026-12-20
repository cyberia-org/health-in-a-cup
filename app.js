const FALLBACK = [
  {id:1,name:"Orange Juice",category:"Juices",price:60,veg:true},
  {id:2,name:"Watermelon Juice",category:"Juices",price:50,veg:true},
  {id:3,name:"Mixed Fruit Juice",category:"Juices",price:80,veg:true},
  {id:4,name:"Sugarcane Juice",category:"Juices",price:40,veg:true},
  {id:5,name:"Mango Shake",category:"Shakes",price:90,veg:true},
  {id:6,name:"Banana Shake",category:"Shakes",price:70,veg:true},
  {id:7,name:"Cold Coffee",category:"Shakes",price:80,veg:true},
  {id:8,name:"Berry Smoothie",category:"Smoothies",price:110,veg:true},
  {id:9,name:"Fruit Salad",category:"Salads",price:90,veg:true},
  {id:10,name:"Sprouts Chaat",category:"Salads",price:70,veg:true}];
let wasm = null;
try { wasm = await import("./pkg/cup_wasm.js"); await wasm.default(); } catch (e) { console.info("WASM unavailable, using fallback", e.message); wasm = null; }
const menu = c => wasm ? JSON.parse(wasm.menu_json(c)) : FALLBACK.filter(i => c === "All" || i.category === c);
const total = ids => wasm ? wasm.order_total(ids.join(",")) : ids.reduce((s, id) => s + (FALLBACK.find(i => i.id === id)?.price ?? 0), 0);
const cats = ["All","Juices","Shakes","Smoothies","Salads"];
let cur = "All", picks = [];
const tabs = document.getElementById("tabs"), list = document.getElementById("items"), tot = document.getElementById("total");
function render(){
  tabs.replaceChildren(...cats.map(c => { const b = document.createElement("button"); b.textContent = c; b.setAttribute("role","tab"); b.setAttribute("aria-selected", c === cur); b.onclick = () => { cur = c; render(); }; return b; }));
  list.replaceChildren(...menu(cur).map(i => { const li = document.createElement("li");
    const s = document.createElement("span"); s.innerHTML = `<span class="${i.veg?"veg":"nonveg"}">●</span> `; s.append(`${i.name} – ₹${i.price}`);
    const b = document.createElement("button"); b.textContent = "Add"; b.onclick = () => { picks.push(i.id); upd(); };
    li.append(s, b); return li; }));
  upd();
}
function upd(){ tot.textContent = "₹" + total(picks); }
document.getElementById("clear").onclick = () => { picks = []; upd(); };
render();
