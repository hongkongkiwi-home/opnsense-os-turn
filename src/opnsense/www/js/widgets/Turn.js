/*
 * OPNsense Dashboard Widget for os-turn (STUN/TURN)
 */

const esc = (v) => $('<div>').text(v == null ? '' : String(v)).html();

const injectStyles = () => {
    if (document.getElementById('turn-widget-styles')) return;
    const style = document.createElement('style');
    style.id = 'turn-widget-styles';
    style.textContent = `
        .turn-w-root { padding: 10px 12px 12px; display: flex; flex-direction: column; gap: 10px; font-variant-numeric: tabular-nums; }
        .turn-w-top { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px; }
        .turn-w-pill { display: inline-flex; align-items: center; gap: 5px; padding: 3px 9px; border-radius: 999px; font-size: 11.5px; font-weight: 600; line-height: 1.3; white-space: nowrap; }
        .turn-w-pill.ok { background: rgba(34, 197, 94, 0.16); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.38); }
        .turn-w-pill.err { background: rgba(239, 68, 68, 0.16); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.40); }
        .turn-w-pill.muted { background: rgba(148, 163, 184, 0.12); color: #9ca3af; border: 1px solid rgba(148, 163, 184, 0.28); }
        .turn-w-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; background: currentColor; }
        .turn-w-dot.glow { box-shadow: 0 0 0 3px rgba(34, 197, 94, 0.22); }
        .turn-w-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
        @container (max-width: 300px) { .turn-w-grid { grid-template-columns: 1fr; } }
        .turn-w-item { background: rgba(148, 163, 184, 0.08); border: 1px solid rgba(148, 163, 184, 0.22); border-radius: 8px; padding: 9px 11px; display: flex; flex-direction: column; gap: 3px; min-width: 0; }
        .turn-w-label { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; opacity: 0.65; }
        .turn-w-val { font-size: 12px; font-weight: 600; line-height: 1.35; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; overflow-wrap: anywhere; word-break: normal; }
        .turn-w-empty { text-align: center; padding: 14px 10px; opacity: 0.75; font-size: 12.5px; }
    `;
    document.head.appendChild(style);
};

export default class Turn extends BaseTableWidget {
    constructor() {
        super();
        this.tickTimeout = 15;
    }

    getGridOptions() {
        return {
            minW: 4,
            sizeToContent: 320
        };
    }

    getMarkup() {
        injectStyles();
        const $container = $('<div class="turn-w-root" id="turn-widget-body"></div>');
        $container.html('<div class="turn-w-empty">Loading...</div>');
        return $container;
    }

    async onWidgetTick() {
        const $root = $('#turn-widget-body');
        const t = this.translations || {};
        let data = null;
        try {
            data = await this.ajaxCall('/api/turn/service/stats');
        } catch (_e) {
            data = null;
        }
        if (!data || !data.ok) {
            $root.html(`<div class="turn-w-empty"><span class="turn-w-pill muted"><span class="turn-w-dot"></span>${esc(t.unavailable || 'Unavailable')}</span></div>`);
            return;
        }

        let pill;
        if (data.disabled === '1') {
            pill = `<span class="turn-w-pill muted"><span class="turn-w-dot"></span>${esc(t.disabled || 'Disabled')}</span>`;
        } else if (data.running === '1') {
            pill = `<span class="turn-w-pill ok"><span class="turn-w-dot glow"></span>${esc(t.running || 'Running')}</span>`;
        } else {
            pill = `<span class="turn-w-pill err"><span class="turn-w-dot"></span>${esc(t.stopped || 'Stopped')}</span>`;
        }

        const engine = data.engine === 'rust' ? 'turn-rs' : 'coturn';
        const ports = [`${esc(data.listening_port)}/udp+tcp`];
        if (data.tls_enabled === '1') {
            ports.push(`${esc(data.tls_port)}/tls`);
        }
        const relay = `${esc(data.relay_min_port)}-${esc(data.relay_max_port)}/udp`;
        const realm = data.realm || '-';

        $root.html(`
            <div class="turn-w-top">
                ${pill}
                <span class="turn-w-pill muted">${esc(engine)}</span>
            </div>
            <div class="turn-w-grid">
                <div class="turn-w-item"><span class="turn-w-label">${esc(t.ports || 'Listen Ports')}</span><span class="turn-w-val">${ports.join(' · ')}</span></div>
                <div class="turn-w-item"><span class="turn-w-label">${esc(t.relay || 'Relay Range')}</span><span class="turn-w-val">${relay}</span></div>
                <div class="turn-w-item"><span class="turn-w-label">${esc(t.engine || 'Engine')}</span><span class="turn-w-val">${esc(engine)}</span></div>
                <div class="turn-w-item"><span class="turn-w-label">${esc(t.realm || 'Realm')}</span><span class="turn-w-val">${esc(realm)}</span></div>
            </div>
        `);
    }
}
