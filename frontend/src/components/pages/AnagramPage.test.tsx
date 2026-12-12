import { fireEvent, render, screen } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'
import AnagramPage from './AnagramPage'

const { getAnagram } = vi.hoisted(() => ({
  getAnagram: vi.fn(() => [['matita', 'latina']]),
}))

vi.mock('anagram', () => ({ get_anagram: getAnagram }))
vi.mock('../atoms/ParticlesBackground', () => ({ default: () => null }))

beforeEach(() => {
  getAnagram.mockClear()
  vi.stubGlobal(
    'fetch',
    vi.fn(() => Promise.resolve({ text: () => Promise.resolve('parola\nlatina\nmatita') })),
  )
})

it('finds anagrams for the typed phrase', async () => {
  render(<AnagramPage />)

  fireEvent.change(screen.getByPlaceholderText('Frase da anagrammare...'), {
    target: { value: 'Mattia Natali' },
  })
  fireEvent.click(screen.getByRole('button', { name: /Trova gli anagrammi/i }))

  expect(getAnagram).toHaveBeenCalledWith('Mattia Natali', expect.any(Array))
  expect(await screen.findByText('matita · latina')).toBeTruthy()
})
