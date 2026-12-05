(function () {
  if (window.__onvifAudio) return;
  const RATE = 48000;
  let ctx = null;
  let nextTime = 0;
  let running = false;
  let controller = null;
  const sources = new Set();

  function ensureContext() {
    if (!ctx) {
      const Ctor = window.AudioContext || window.webkitAudioContext;
      ctx = new Ctor({ sampleRate: RATE, latencyHint: 'interactive' });
    }
    if (ctx.state === 'suspended') {
      ctx.resume().catch(function () {});
    }
  }

  function clearSources() {
    for (const source of sources) {
      try { source.stop(); } catch (err) {}
    }
    sources.clear();
    nextTime = 0;
  }

  function schedule(samples) {
    if (!running || samples.length === 0) return;
    const buffer = ctx.createBuffer(1, samples.length, RATE);
    buffer.getChannelData(0).set(samples);
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.connect(ctx.destination);
    const now = ctx.currentTime;
    if (nextTime < now + 0.03) nextTime = now + 0.03;
    if (nextTime - now > 0.35) {
      clearSources();
      nextTime = now + 0.03;
    }
    source.onended = function () { sources.delete(source); };
    sources.add(source);
    source.start(nextTime);
    nextTime += samples.length / RATE;
  }

  async function start(id, base) {
    stop();
    ensureContext();
    running = true;
    const current = new AbortController();
    controller = current;
    try {
      const baseUrl = base || '';
      const response = await fetch(baseUrl + '/audio/' + encodeURIComponent(id), {
        cache: 'no-store',
        signal: current.signal,
      });
      if (!response.ok || !response.body) {
        throw new Error('audio HTTP ' + response.status);
      }
      const reader = response.body.getReader();
      let leftover = new Uint8Array(0);
      while (running && controller === current) {
        const chunk = await reader.read();
        if (chunk.done) break;
        let bytes = chunk.value;
        if (leftover.length) {
          const merged = new Uint8Array(leftover.length + bytes.length);
          merged.set(leftover);
          merged.set(bytes, leftover.length);
          bytes = merged;
        }
        const count = Math.floor(bytes.length / 2);
        if (count > 0) {
          const view = new DataView(bytes.buffer, bytes.byteOffset, count * 2);
          const samples = new Float32Array(count);
          for (let i = 0; i < count; i++) {
            samples[i] = view.getInt16(i * 2, true) / 32768;
          }
          schedule(samples);
        }
        leftover = bytes.subarray(count * 2);
      }
    } catch (err) {
      if (err.name !== 'AbortError') {
        console.error('audio:', err);
        clearSources();
      }
    } finally {
      if (controller === current) {
        controller = null;
        running = false;
      }
    }
  }

  function stop() {
    running = false;
    if (controller) {
      controller.abort();
      controller = null;
    }
    clearSources();
  }

  const unlock = function () {
    try { ensureContext(); } catch (err) { console.error('audio unlock:', err); }
  };
  document.addEventListener('pointerdown', unlock, true);
  document.addEventListener('keydown', unlock, true);

  function state() {
    return {
      context: ctx ? ctx.state : 'none',
      running: running,
      scheduled: sources.size,
      ahead: ctx && running ? nextTime - ctx.currentTime : 0,
      sampleRate: ctx ? ctx.sampleRate : 0,
    };
  }

  window.__onvifAudio = { start: start, stop: stop, state: state };
})();
