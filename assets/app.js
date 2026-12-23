(function () {
  "use strict";

  var DATA = JSON.parse(document.getElementById("todo-data").textContent);
  var state = { filter: "all", query: "" };
  var searchInput = document.getElementById("search");

  var ESC = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, function (ch) { return ESC[ch]; });
  }

  function $(id) { return document.getElementById(id); }

  function matchesQuery(task) {
    if (!state.query) return true;
    var haystack = [
      task.title,
      task.note,
      task.tags.join(" "),
      task.tags.map(function (t) { return "#" + t; }).join(" ")
    ].join(" ").toLowerCase();
    return haystack.indexOf(state.query) !== -1;
  }

  /* ---------- Rendering ---------- */

  function renderHero() {
    var s = DATA.stats;
    $("hero-date").textContent = DATA.date_label + " " + DATA.weekday;
    $("day-number").textContent = DATA.day_number;
    $("month-cn").textContent = DATA.month_cn;
    $("weekday").textContent = DATA.weekday;
    $("year").textContent = DATA.year;
    $("percent").textContent = s.percent;
    $("progress-note").textContent = s.total_today
      ? "已完成 " + s.done_today + " / " + s.total_today + " 项"
      : "今天还没有任务";
    $("footer-time").textContent = "数据截至 " + DATA.generated_at;
    document.title = DATA.today + " 今日待办";

    var meter = $("meter");
    if (!s.total_today) {
      meter.innerHTML = '<span class="seg empty"></span>';
    } else {
      var parts = [];
      if (s.done_today) parts.push('<span class="seg done" style="flex:' + s.done_today + '"></span>');
      if (s.overdue) parts.push('<span class="seg overdue" style="flex:' + s.overdue + '"></span>');
      if (s.open_today) parts.push('<span class="seg open" style="flex:' + s.open_today + '"></span>');
      meter.innerHTML = parts.join("");
    }
    meter.setAttribute(
      "aria-label",
      "今日共 " + s.total_today + " 项：已完成 " + s.done_today + "，逾期 " + s.overdue + "，今日待办 " + s.open_today
    );

    $("legend").innerHTML = [
      ["done", "已完成", s.done_today],
      ["overdue", "逾期", s.overdue],
      ["open", "今日待办", s.open_today]
    ].map(function (item) {
      return '<li><span class="swatch ' + item[0] + '"></span>' + item[1] + " <b>" + item[2] + "</b></li>";
    }).join("");
  }

  function renderFilters() {
    var s = DATA.stats;
    var defs = [
      ["all", "全部", s.total_today],
      ["open", "待办", s.open_today + s.overdue],
      ["done", "已完成", s.done_today]
    ];
    $("filters").innerHTML = defs.map(function (item) {
      return '<button type="button" class="filter-btn" data-filter="' + item[0] + '" aria-pressed="' +
        (state.filter === item[0]) + '">' + item[1] + '<span class="count">' + item[2] + "</span></button>";
    }).join("");
  }

  function syncFilters() {
    var buttons = document.querySelectorAll(".filter-btn");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute("aria-pressed", String(buttons[i].getAttribute("data-filter") === state.filter));
    }
  }

  function tagsHtml(task) {
    if (!task.tags.length) return "";
    return '<span class="task-tags">' + task.tags.map(function (tag) {
      return '<button type="button" class="tag" data-tag="' + esc(tag) + '" title="按标签筛选" aria-label="按标签 #' +
        esc(tag) + ' 筛选">#' + esc(tag) + "</button>";
    }).join("") + "</span>";
  }

  function taskHtml(task, opts) {
    opts = opts || {};
    var meta = [];
    if (opts.overdue) {
      meta.push('<span class="overdue-pill">逾期 ' + task.overdue_days + " 天</span>");
    }
    if (opts.done) {
      if (task.due_date !== DATA.today) {
        meta.push('<span class="was-due">原定 ' + esc(task.due_label) + "</span>");
      }
      meta.push('<span class="time">' + esc(task.completed_time || task.completed_label) + "</span>");
    }
    var side = meta.length ? '<div class="task-side"><div class="task-meta">' + meta.join("") + "</div></div>" : "";
    return '<li class="task' + (opts.done ? " is-done" : "") + '">' +
      '<span class="prio p' + task.priority + '" title="' + esc(task.priority_name) + '优先级">' + esc(task.priority_label) + "</span>" +
      '<div class="task-body">' +
        '<p class="task-title">' +
          (opts.done ? '<span class="check" aria-hidden="true">✓</span>' : "") +
          '<span class="title-text">' + esc(task.title) + "</span>" +
          tagsHtml(task) +
        "</p>" +
        (task.note ? '<p class="task-note">' + esc(task.note) + "</p>" : "") +
      "</div>" +
      side +
    "</li>";
  }

  function panelHtml(kind, title, count, tasks, opts) {
    return '<section class="panel panel-' + kind + '" aria-label="' + title + '">' +
      '<div class="panel-head">' +
        '<h2 class="tab ' + kind + '">' + title + '<span class="count">' + count + "</span></h2>" +
      "</div>" +
      '<ul class="task-list">' + tasks.map(function (task) { return taskHtml(task, opts); }).join("") + "</ul>" +
    "</section>";
  }

  function emptyHtml(title, text, showClear) {
    return '<section class="panel empty-panel"><div class="empty">' +
      '<svg class="empty-art" viewBox="0 0 80 80" fill="none" aria-hidden="true">' +
        '<rect x="15" y="11" width="44" height="56" rx="4" fill="#F8FAF9" stroke="#0D1B2A" stroke-width="2.5"></rect>' +
        '<path d="M25 27H49M25 37H43M25 47H37" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round" stroke-dasharray="2 6"></path>' +
        '<circle cx="58" cy="56" r="14" fill="#FFD84D" stroke="#0D1B2A" stroke-width="2.5"></circle>' +
        '<path d="M58 50V62M52 56H64" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round"></path>' +
      "</svg>" +
      '<p class="empty-title">' + title + "</p>" +
      '<p class="empty-text">' + text + "</p>" +
      (showClear ? '<button type="button" class="empty-btn" data-action="clear-search">清除搜索</button>' : "") +
    "</div></section>";
  }

  function renderMain() {
    var showOpen = state.filter !== "done";
    var showDone = state.filter !== "open";
    var overdue = showOpen ? DATA.overdue.filter(matchesQuery) : [];
    var todayTasks = showOpen ? DATA.today_tasks.filter(matchesQuery) : [];
    var doneTasks = showDone ? DATA.completed_today.filter(matchesQuery) : [];
    var upcomingAll = DATA.stats.upcoming_all != null ? DATA.stats.upcoming_all : DATA.stats.upcoming_7;
    var html = [];
    var shown = 0;

    if (overdue.length) {
      html.push(panelHtml("overdue", "逾期", overdue.length, overdue, { overdue: true }));
      shown += overdue.length;
    }
    if (todayTasks.length) {
      html.push(panelHtml("today", "今天", todayTasks.length, todayTasks));
      shown += todayTasks.length;
    }
    if (doneTasks.length) {
      html.push(panelHtml("done", "已完成", doneTasks.length, doneTasks, { done: true }));
      shown += doneTasks.length;
    }

    if (!shown) {
      if (state.query) {
        html.push(emptyHtml("没有找到匹配的任务", "换个关键词，或清除搜索后再看看。", true));
      } else if (state.filter === "done") {
        html.push(emptyHtml("还没有完成的任务", "完成一项后，它会出现在这里。"));
      } else if (state.filter === "open" && DATA.stats.done_today > 0) {
        html.push(emptyHtml("今天的任务都完成了", "没有逾期，也没有待办。给自己留一点空白。"));
      } else if (upcomingAll > 0) {
        html.push(emptyHtml("今天没有待办", "未来的安排都在「接下来」里，或者安心享受今天。"));
      } else {
        html.push(emptyHtml("今天没有待办", '<span>在终端运行</span><code>todo.py add "第一件事"</code><span>或直接享受空白。</span>'));
      }
    }
    $("main-col").innerHTML = html.join("");
  }

  function renderUpcoming() {
    var panel = $("upcoming-panel");
    var workspace = $("workspace");
    if (state.filter === "done") {
      panel.hidden = true;
      workspace.classList.add("single");
      return;
    }
    panel.hidden = false;
    workspace.classList.remove("single");

    var groups = [];
    DATA.upcoming_groups.forEach(function (group) {
      var tasks = group.tasks.filter(matchesQuery);
      if (tasks.length) groups.push({ label: group.label, human: group.human, tasks: tasks });
    });
    var shown = groups.reduce(function (sum, group) { return sum + group.tasks.length; }, 0);
    var s = DATA.stats;
    var upcomingAll = s.upcoming_all != null ? s.upcoming_all : s.upcoming_7;
    var html = '<div class="panel-head">' +
      '<h2 class="tab upcoming">接下来<span class="count">' + (state.query ? shown : upcomingAll) + "</span></h2>" +
    "</div>";

    if (!groups.length) {
      html += '<p class="side-empty">' + (state.query ? "没有匹配的安排。" : "未来没有安排。") + "</p>";
    } else {
      html += groups.map(function (group) {
        return '<div class="up-group">' +
          '<div class="up-day"><span class="up-date">' + esc(group.label) + '</span><span class="up-human">' + esc(group.human) + "</span></div>" +
          '<ul class="up-list">' + group.tasks.map(function (task) {
            var tags = task.tags.length
              ? '<span class="up-tags">' + task.tags.map(function (tag) {
                  return '<button type="button" class="up-tag" data-tag="' + esc(tag) + '" aria-label="按标签 #' + esc(tag) + ' 筛选">#' + esc(tag) + "</button>";
                }).join(" ") + "</span>"
              : "";
            return '<li class="up-task">' +
              '<span class="up-prio p' + task.priority + '">' + esc(task.priority_label) + "</span>" +
              '<span class="up-title">' + esc(task.title) + tags + "</span></li>";
          }).join("") + "</ul>" +
        "</div>";
      }).join("");
    }
    panel.innerHTML = html;
  }

  function renderAll() {
    renderMain();
    renderUpcoming();
    syncFilters();
    $("clear-search").classList.toggle("show", searchInput.value.length > 0);
  }

  /* ---------- Events ---------- */

  function clearSearch(focus) {
    searchInput.value = "";
    state.query = "";
    renderAll();
    if (focus) searchInput.focus();
  }

  $("filters").addEventListener("click", function (event) {
    var button = event.target.closest("[data-filter]");
    if (!button) return;
    state.filter = button.getAttribute("data-filter");
    renderAll();
  });

  searchInput.addEventListener("input", function () {
    state.query = searchInput.value.trim().toLowerCase();
    renderAll();
  });

  searchInput.addEventListener("keydown", function (event) {
    if (event.key === "Escape") clearSearch(true);
  });

  $("clear-search").addEventListener("click", function () { clearSearch(true); });

  document.addEventListener("click", function (event) {
    var tag = event.target.closest("[data-tag]");
    if (tag) {
      var value = "#" + tag.getAttribute("data-tag");
      searchInput.value = value;
      state.query = value.toLowerCase();
      renderAll();
      return;
    }
    var clear = event.target.closest('[data-action="clear-search"]');
    if (clear) clearSearch(true);
  });

  renderHero();
  renderFilters();
  renderAll();
})();
