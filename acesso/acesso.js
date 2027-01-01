// Language: Portuguese in Portugal, English elsewhere; the choice made with the button is kept in this browser.
(function () {
  "use strict";
  // The key of the form service (public by design: it only lets a form send to its owner). Empty = preview, nothing is sent.
  var ACCESS_KEY = "19df2fc3-e982-43bd-a99f-261ae9dc464d";
  var BACKUP = "https://formspree.io/f/xpprblob";
  var root = document.documentElement;
  function fromPortugal() {
    var zone = "";
    try { zone = Intl.DateTimeFormat().resolvedOptions().timeZone || ""; } catch (e) { /* old browsers */ }
    if (zone === "Europe/Lisbon" || zone === "Atlantic/Azores" || zone === "Atlantic/Madeira") return true;
    var langs = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || ""];
    return /^pt-pt/i.test(langs[0] || "");
  }
  function set(lang, keep) {
    root.setAttribute("lang", lang);
    if (keep) { try { localStorage.setItem("a24-lang", lang); } catch (e) { /* private mode */ } }
  }
  var saved = null;
  try { saved = localStorage.getItem("a24-lang"); } catch (e) { /* private mode */ }
  set(saved === "pt" || saved === "en" ? saved : (fromPortugal() ? "pt" : "en"), false);
  document.getElementById("lang").addEventListener("click", function () { set(root.getAttribute("lang") === "pt" ? "en" : "pt", true); });


  // Progress: remembers (only in this browser) which buttons were touched. It says "opened", never "done", because the page cannot know more.
  (function () {
    var list = document.getElementById("steps");
    if (!list) return;
    var items = list.querySelectorAll("li");
    var texts = {
      pt: ["Aberto. Se a página do grupo deixou entrar, passar ao passo 2.", "Aberto. Se aparecer «You are a tester», passar ao passo 3.", "Aberto. Quando a Play Store mostrar «Instalar», tocar nele."],
      en: ["Opened. If the group page let you in, go on to step 2.", "Opened. If “You are a tester” appears, go on to step 3.", "Opened. When the Play Store shows “Install”, touch it."]
    };
    function mark(i) {
      var li = items[i]; if (!li || li.classList.contains("seen")) return;
      li.classList.add("seen");
      var p = document.createElement("p"); p.className = "next";
      p.innerHTML = '<span data-l="pt">' + texts.pt[i] + '</span><span data-l="en">' + texts.en[i] + '</span>';
      li.querySelector("div").appendChild(p);
    }
    items.forEach(function (li, i) {
      var a = li.querySelector("a.send");
      var key = "a24-step-" + (i + 1);
      try { if (localStorage.getItem(key)) mark(i); } catch (e) { /* private mode */ }
      a.addEventListener("click", function () {
        try { localStorage.setItem(key, "1"); } catch (e) { /* private mode */ }
        mark(i);
      });
    });
  })();

  // The "?" opens or closes the pictures that show where the Play Store email is.
  var btn = document.getElementById("help-btn"), box = document.getElementById("help");
  var form = document.getElementById("form");
  if (!form) return; // the variant without a form has nothing more to do
  btn.addEventListener("click", function () {
    var open = box.hidden;
    box.hidden = !open;
    btn.setAttribute("aria-expanded", open ? "true" : "false");
  });
  document.addEventListener("keydown", function (e) { if (e.key === "Escape" && !box.hidden) { box.hidden = true; btn.setAttribute("aria-expanded", "false"); btn.focus(); } });

  var email = document.getElementById("email"), err = document.getElementById("err");
  var done = document.getElementById("done"), preview = document.getElementById("preview");
  var ok = /^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/;
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var value = email.value.trim();
    err.hidden = ok.test(value);
    if (!ok.test(value)) { email.focus(); return; }
    if (form.elements.botcheck.checked) return; // a robot filled the hidden box
    var send = form.querySelector(".send");
    send.disabled = true;
    function finish(demo) { form.hidden = true; done.hidden = false; preview.hidden = !demo; done.scrollIntoView({ block: "center" }); }
    function fail() { send.disabled = false; err.hidden = false; err.textContent = root.getAttribute("lang") === "pt" ? "Não foi possível enviar. Tentar de novo daqui a pouco." : "Could not send. Please try again in a moment."; }
    // Without a key nothing can be sent: only the preview (address ending in #demo) shows the confirmation, marked as a demo.
    if (!ACCESS_KEY) { if (location.hash === "#demo") finish(true); else fail(); return; }
    var subject = form.elements.subject.value;
    function post(url, body) {
      return fetch(url, { method: "POST", headers: { "Content-Type": "application/json", "Accept": "application/json" }, body: JSON.stringify(body) })
        .then(function (r) { return r.json().then(function (j) { return { ok: r.ok, json: j }; }); });
    }
    // The main service first; the backup one only if the first does not accept the request.
    post("https://api.web3forms.com/submit", { access_key: ACCESS_KEY, subject: subject, email: value, from_name: "Almighty 24" })
      .then(function (r) { if (r.ok && r.json && r.json.success) return true; throw new Error("no"); })
      .catch(function () { return post(BACKUP, { email: value, _subject: subject }).then(function (r) { return r.ok && !(r.json && r.json.errors); }); })
      .then(function (sent) { if (sent) finish(false); else fail(); })
      .catch(fail);
  });
})();
