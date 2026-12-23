(function () {
  var raw = null;
  try {
    raw = localStorage.getItem("todotoday.theme");
  } catch (e) {}
  var mode = raw === "light" || raw === "dark" || raw === "system" ? raw : "system";
  var dark =
    mode === "dark" ||
    (mode === "system" &&
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.classList.toggle("dark", dark);
  document.documentElement.style.colorScheme = dark ? "dark" : "light";
})();
