// youtube-rs website: OS auto-detection, live release metadata from /api/latest, and checksum copy.
(function () {
  'use strict';

  function detectOS() {
    var ua = (navigator.userAgent || '').toLowerCase();
    var plat = (navigator.platform || '').toLowerCase();
    if (ua.indexOf('mac') !== -1 || plat.indexOf('mac') !== -1) return 'macos';
    if (ua.indexOf('linux') !== -1 && ua.indexOf('android') === -1) return 'linux';
    if (ua.indexOf('win') !== -1 || plat.indexOf('win') !== -1) return 'windows';
    return null;
  }

  var OS_LABELS = {
    windows: { name: 'Windows', cta: 'Download for Windows', meta: 'Windows 10 / 11 (x64)' },
    macos: { name: 'macOS', cta: 'Download for macOS', meta: 'macOS Apple Silicon' },
    linux: { name: 'Linux', cta: 'Download for Linux', meta: 'Linux x86_64 (Wayland & X11)' },
  };

  var detected = detectOS();
  if (detected && OS_LABELS[detected]) {
    var primaryBtn = document.getElementById('primary-dl');
    var primaryLabel = document.getElementById('primary-dl-label');
    if (primaryBtn && primaryLabel) {
      primaryBtn.href = '/download/' + detected;
      primaryLabel.textContent = OS_LABELS[detected].cta;
    }
    var card = document.querySelector('.os-card[data-os="' + detected + '"]');
    if (card) {
      card.classList.add('detected');
      var badge = card.querySelector('.os-badge');
      if (badge) badge.hidden = false;
    }
  }

  function fmtMB(bytes) {
    return bytes ? Math.round(bytes / 1048576) + ' MB' : '';
  }

  // Pull newest release version, per-OS sizes, and changelog from our edge Worker.
  fetch('/api/latest', { cache: 'no-store' })
    .then(function (r) {
      if (!r.ok) throw new Error(r.status);
      return r.json();
    })
    .then(function (release) {
      if (!release || !release.version) return;
      var sizes = release.sizes || {};
      var osKey = detected || 'windows';
      var osSize = fmtMB(sizes[osKey]);
      var meta = detected && OS_LABELS[detected] ? OS_LABELS[detected].meta : 'Windows, macOS & Linux';
      var fileEl = document.getElementById('file');
      if (fileEl) {
        fileEl.textContent = 'Version ' + release.version + (osSize ? ', ' + osSize : '') + ' · ' + meta;
      }
      ['windows', 'macos', 'linux'].forEach(function (k) {
        var el = document.querySelector('[data-size="' + k + '"]');
        if (el && sizes[k]) {
          el.textContent = 'Version ' + release.version + ' · ' + fmtMB(sizes[k]);
        }
      });

      var notes = (release.notes || []).filter(function (line) { return line.length > 2; });
      if (!notes.length) return;
      var list = document.getElementById('new-list');
      notes.forEach(function (line) {
        var item = document.createElement('li');
        item.textContent = line.replace(/^[-*•]\s*/, '');
        list.appendChild(item);
      });
      document.getElementById('new-title').textContent = "What's new in " + release.version;
      document.getElementById('new').hidden = false;
      document.getElementById('notes').hidden = false;
    })
    .catch(function () { /* static fallback copy stays visible */ });

  // Copy checksum verification command.
  Array.prototype.forEach.call(document.querySelectorAll('.copy'), function (button) {
    button.addEventListener('click', function () {
      var target = document.getElementById(button.getAttribute('data-copy'));
      if (!target) return;
      navigator.clipboard.writeText(target.textContent).then(function () {
        button.textContent = 'Copied';
        setTimeout(function () { button.textContent = 'Copy'; }, 1600);
      });
    });
  });
})();
