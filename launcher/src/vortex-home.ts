import { icons, pathsReady } from './controls'
import { t } from './i18n'
import { isOrionHome, orionMark } from './orion-scene'
import { firstRunPlayHint, firstRunReady } from './pages/first-run'
import { gameFileWarning, graphicsSummary, playHeading } from './pages/play'
import { shadersReady } from './preparation'
import { el, replaceContent, selectedRuntimes, tx } from './render'
import { state } from './state'
import { esc } from './ui'

let lastRendered = ''

export function renderHomeShell(): string {
  return `<section class="vc-home" id="vc-home" aria-label="Vortex-City"></section>`
}

export function updateHomeDashboard(): void {
  const dash = el('vc-home')
  if (!dash) return
  const visible = isOrionHome()
  dash.hidden = !visible
  dash.setAttribute('aria-hidden', String(!visible))

  const [heading, subtitle] = playHeading()
  const active = !!state.process?.active
  const playing = active && state.process?.kind === 'play'
  const preparing = active && state.process?.kind === 'shaders'
  const joining = state.starting && !!state.runtimeAuto?.active && !state.runtimeAuto.canceling
  const blocked = state.editingProfile || state.stopping || (!joining && (state.starting || state.runtimeBusy)) ||
    state.updateInstalling || !!state.setupBusy || !!state.benchmarkActive
  const playLabel = active
    ? state.stopping ? (playing ? t('Stopping…') : t('Canceling…')) : playing ? t('Stop game') : t('Cancel')
    : joining ? t('Play now') : state.starting ? t('Starting…') : t('Play')
  const playDisabled = !!state.stopping || (active ? !!state.starting : !!blocked || !firstRunReady())
  const playTitle = !active && !firstRunReady() ? firstRunPlayHint() : ''
  const prepDisabled = !!state.runtimeBusy || !!state.runtimeAuto?.active || blocked || active || !firstRunReady() || !pathsReady('shaders', state.pathStates)

  const ready = shadersReady()
  const shaderState = preparing ? 'warn' : ready ? 'ok' : 'idle'
  const shaderValue = preparing ? t('Preparing shaders') : ready ? t('Shaders ready') : t('Not checked')
  const shaderAction = preparing || ready ? 'data-tab="Logs"' : 'data-process="shaders"'

  const { recommended, pending, verified } = selectedRuntimes()
  const checked = state.runtimesChecked && !!recommended.length
  const runtimeState = !checked ? 'idle' : pending.length ? 'warn' : 'ok'
  const runtimeValue = checked ? t('{0}/{1} Verified', verified, recommended.length) : t('Not checked')

  const badChecks = state.setupChecks.filter(check => check.status === 'bad' || check.status === 'warn').length
  const warning = gameFileWarning()
  const healthState = warning || badChecks > 0 ? 'warn' : 'ok'
  const healthValue = warning || state.config?.paths?.gameDir || t('Game folder')

  const spec = firstRunReady() ? graphicsSummary() : firstRunPlayHint()
  const ver = state.boot?.appVersion ? `v${state.boot.appVersion}` : ''

  const html = `
    <div class="vc-home-inner">
      <div class="vc-hero-card">
        <div class="vc-hero-top">
          <div class="vc-hero-brand">
            ${orionMark(62, 'vc-hero-mark')}
            <div class="vc-hero-copy">
              <div class="vc-eyebrow-row">
                <span class="vc-eyebrow">VORTEX-CITY</span>
                ${ver ? `<button type="button" class="vc-ver-pill" popovertarget="update-menu" title="${tx('Check for updates')}">${esc(ver)}</button>` : ''}
              </div>
              <h1 class="vc-hero-title">${esc(heading)}</h1>
              ${subtitle ? `<p class="vc-hero-sub">${esc(subtitle)}</p>` : ''}
            </div>
          </div>
          <div class="vc-spec-chip" title="${esc(spec)}">
            ${icons.settings}<span><bdi>${esc(spec)}</bdi></span>
          </div>
        </div>
        <div class="vc-hero-actions">
          <button type="button" class="btn primary vc-hero-play${active ? ' is-running' : ''}" data-action="topbar-launch"${playDisabled ? ' disabled' : ''}${playTitle ? ` title="${esc(playTitle)}"` : ''}>
            ${active ? icons.stop : icons.play}<span>${esc(playLabel)}</span>
          </button>
          <button type="button" class="btn vc-hero-prep" data-action="prepare-play"${prepDisabled ? ' disabled' : ''}>
            ${icons.shaders}<span>${tx('Prepare & play')}</span>
          </button>
          <button type="button" class="btn ghost vc-hero-palette" data-action="open-palette">
            ${icons.palette}<span>${tx('Palette Studio')}</span>
          </button>
        </div>
      </div>

      <div class="vc-bento-grid">
        <button type="button" class="vc-bento-card ${shaderState}" ${shaderAction}>
          <div class="vc-bento-head">
            <span class="vc-bento-dot" aria-hidden="true"></span>
            <span class="vc-bento-label">${tx('Shaders')}</span>
          </div>
          <strong class="vc-bento-val"><bdi>${esc(shaderValue)}</bdi></strong>
        </button>

        <button type="button" class="vc-bento-card ${runtimeState}" data-tab="Runtimes">
          <div class="vc-bento-head">
            <span class="vc-bento-dot" aria-hidden="true"></span>
            <span class="vc-bento-label">${tx('Runtimes')}</span>
          </div>
          <strong class="vc-bento-val"><bdi>${esc(runtimeValue)}</bdi></strong>
        </button>

        <button type="button" class="vc-bento-card ${healthState}" data-action="rail-status">
          <div class="vc-bento-head">
            <span class="vc-bento-dot" aria-hidden="true"></span>
            <span class="vc-bento-label">${tx('Health')}</span>
          </div>
          <strong class="vc-bento-val"><bdi>${esc(healthValue)}</bdi></strong>
        </button>
      </div>
    </div>`

  if (html !== lastRendered || !dash.childElementCount) {
    lastRendered = html
    replaceContent(dash, html)
  }
}
