import React from 'react'
import Particles, { ParticlesProvider } from '@tsparticles/react'
import { loadSlim } from '@tsparticles/slim'
import type { ISourceOptions } from '@tsparticles/engine'

const style: React.CSSProperties = {
  pointerEvents: 'none',
  position: 'fixed',
  top: 0,
  bottom: 0,
  left: 0,
  right: 0,
}

// Keep this object stable: the particles container is reloaded whenever the
// `options` identity changes, which would happen on every render otherwise.
const options: ISourceOptions = {
  particles: {
    number: {
      value: 40,
      density: {
        enable: true,
        width: 800,
        height: 800,
      },
    },
    paint: {
      color: {
        value: '#ffffff',
      },
    },
    shape: {
      type: 'circle',
    },
    opacity: {
      value: 0.4,
      animation: {
        enable: true,
        speed: 1,
        sync: false,
      },
    },
    size: {
      value: 3,
      random: true,
      animation: {
        enable: true,
        speed: 4,
        sync: false,
      },
    },
    links: {
      enable: true,
      distance: 70,
      color: '#ffffff',
      opacity: 0.1,
      width: 1,
    },
    move: {
      enable: true,
      speed: 2,
      direction: 'none',
      random: false,
      straight: false,
      outModes: {
        default: 'out',
      },
    },
  },
  detectRetina: true,
}

const ParticlesBackground = React.memo(() => (
  <ParticlesProvider init={loadSlim}>
    <Particles
      id="particles-background"
      style={style}
      options={options}
    />
  </ParticlesProvider>
))

ParticlesBackground.displayName = 'ParticlesBackground'

export default ParticlesBackground
