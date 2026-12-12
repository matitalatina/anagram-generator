import { fireEvent, render, screen } from '@testing-library/react'
import { useState } from 'react'
import type { ReactNode } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const { particlesRender } = vi.hoisted(() => ({ particlesRender: vi.fn() }))

vi.mock('@tsparticles/react', () => ({
  default: () => {
    particlesRender()
    return null
  },
  ParticlesProvider: ({ children }: { children?: ReactNode }) => <>{children}</>,
}))

vi.mock('@tsparticles/slim', () => ({ loadSlim: () => Promise.resolve() }))

import ParticlesBackground from './ParticlesBackground'

const Parent = () => {
  const [value, setValue] = useState('')
  return (
    <>
      <input
        aria-label="phrase"
        value={value}
        onChange={(event) => setValue(event.target.value)}
      />
      <ParticlesBackground />
    </>
  )
}

describe('ParticlesBackground', () => {
  beforeEach(() => {
    particlesRender.mockClear()
  })

  it('is not re-rendered when a parent state changes', () => {
    render(<Parent />)
    expect(particlesRender).toHaveBeenCalledTimes(1)

    fireEvent.change(screen.getByLabelText('phrase'), { target: { value: 'ciao' } })

    expect(particlesRender).toHaveBeenCalledTimes(1)
  })
})
