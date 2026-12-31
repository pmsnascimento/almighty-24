// Language: Portuguese for visitors in Portugal (by their time zone or a pt-PT browser), English for everyone else.
// A choice made with the button is kept in this browser. No request is made and nothing is sent anywhere.
(function () {
  "use strict";
  // The Microsoft Store block stays hidden until this is switched on.
  var SHOW_MICROSOFT_STORE = false;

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

  if (SHOW_MICROSOFT_STORE) document.getElementById("store-ms").hidden = false;

  // A light parallax in the top block: the clouds and numbers move a little slower than the page.
  var hero = document.getElementById("hero");
  var far = hero.querySelector(".far"), mid = hero.querySelector(".mid");
  var calm = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!calm) {
    var pending = false, visible = true;
    new IntersectionObserver(function (e) { visible = e[0].isIntersecting; }).observe(hero);
    window.addEventListener("scroll", function () {
      if (pending || !visible) return;
      pending = true;
      requestAnimationFrame(function () {
        var y = window.scrollY;
        far.style.transform = "translate3d(0," + (y * 0.12).toFixed(1) + "px,0)";
        mid.style.transform = "translate3d(0," + (y * 0.25).toFixed(1) + "px,0)";
        pending = false;
      });
    }, { passive: true });
  }
})();
