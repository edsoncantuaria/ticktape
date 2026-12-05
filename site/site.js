// Live clock that the "Punch in" button starts and stops, plus language switch and scroll reveal.
(() => {
  const T = {
    en: { h1: "Time tracking that stays on your machine.", lead: "One timer. Your hours in a local SQLite file. Reports, exports and an honest idle detector. No account, no cloud, no telemetry.", punch: "Punch in", stop: "Punch out", shots: "The whole app, two themes", s1t: "One timer", s1: "Starting a second one is refused. Entries never overlap.", s2t: "Honest idle", s2: "Windows, X11 and GNOME backends. If none works, it says so.", s3t: "Your files", s3: "CSV, JSON, ICS and invoice JSON out; Toggl and Clockify CSV in.", cli: "And a CLI for the keyboard", started: "Punched in at", stopped: "Punched out after" },
    pt: { h1: "Apontamento de horas que fica na sua máquina.", lead: "Um timer. Suas horas num arquivo SQLite local. Relatórios, exportações e um detector de ociosidade honesto. Sem conta, sem nuvem, sem telemetria.", punch: "Bater entrada", stop: "Bater saída", shots: "O app inteiro, dois temas", s1t: "Um timer", s1: "Iniciar um segundo é recusado. Apontamentos nunca se sobrepõem.", s2t: "Ociosidade honesta", s2: "Backends Windows, X11 e GNOME. Se nenhum funciona, ele avisa.", s3t: "Seus arquivos", s3: "Saída em CSV, JSON, ICS e JSON de proposta; entrada de CSV do Toggl e do Clockify.", cli: "E um CLI para o teclado", started: "Entrada às", stopped: "Saída após" },
    es: { h1: "Control de horas que se queda en tu equipo.", lead: "Un temporizador. Tus horas en un archivo SQLite local. Informes, exportaciones y un detector de inactividad honesto. Sin cuenta, sin nube, sin telemetría.", punch: "Marcar entrada", stop: "Marcar salida", shots: "Toda la app, dos temas", s1t: "Un temporizador", s1: "Iniciar un segundo se rechaza. Las entradas nunca se solapan.", s2t: "Inactividad honesta", s2: "Backends Windows, X11 y GNOME. Si ninguno funciona, lo dice.", s3t: "Tus archivos", s3: "Salida en CSV, JSON, ICS y JSON de factura; entrada de CSV de Toggl y Clockify.", cli: "Y una CLI para el teclado", started: "Entrada a las", stopped: "Salida tras" },
  };
  let lang = (navigator.language || "en").slice(0, 2);
  if (!T[lang]) lang = "en";
  let startedAt = null;

  const clock = document.getElementById("clock");
  const punch = document.getElementById("punch");
  const note = document.getElementById("punchNote");
  const pad = (n) => String(n).padStart(2, "0");
  const fmt = (ms) => { const s = Math.floor(ms / 1000); return `${pad(Math.floor(s / 3600))}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`; };

  function render() {
    document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
    document.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = T[lang][el.dataset.i18n]; });
    punch.firstElementChild.textContent = T[lang][startedAt ? "stop" : "punch"];
    document.querySelectorAll(".langs button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.lang === lang)));
  }

  function tick() { if (startedAt) clock.textContent = fmt(Date.now() - startedAt); }

  punch.addEventListener("click", () => {
    punch.classList.add("down");
    setTimeout(() => punch.classList.remove("down"), 140);
    if (startedAt) {
      note.textContent = `${T[lang].stopped} ${fmt(Date.now() - startedAt)}`;
      startedAt = null;
      clock.classList.remove("running");
    } else {
      startedAt = Date.now();
      clock.classList.add("running");
      note.textContent = `${T[lang].started} ${new Date().toLocaleTimeString(lang === "pt" ? "pt-BR" : lang)}`;
    }
    render();
  });

  document.querySelectorAll(".langs button").forEach((b) => b.addEventListener("click", () => { lang = b.dataset.lang; render(); }));
  setInterval(tick, 250);
  render();

  const io = new IntersectionObserver((entries) => entries.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("on"); io.unobserve(e.target); } }), { threshold: 0.15 });
  document.querySelectorAll(".reveal").forEach((el) => io.observe(el));
})();
