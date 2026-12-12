import { fireEvent, render, screen } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'
import AnagramPage from './AnagramPage'

const { getAnagram, writeText } = vi.hoisted(() => ({
  getAnagram: vi.fn(() => [['matita', 'latina']]),
  writeText: vi.fn(() => Promise.resolve()),
}))

vi.mock('anagram', () => ({ get_anagram: getAnagram }))
vi.mock('../atoms/ParticlesBackground', () => ({ default: () => null }))

beforeEach(() => {
  getAnagram.mockClear()
  writeText.mockClear()
  Object.defineProperty(navigator, 'clipboard', {
    value: { writeText },
    configurable: true,
  })
  vi.stubGlobal(
    'fetch',
    vi.fn(() => Promise.resolve({ text: () => Promise.resolve('parola\nlatina\nmatita') })),
  )
})

async function searchFor(phrase: string) {
  render(<AnagramPage />)
  fireEvent.change(screen.getByPlaceholderText('Frase da anagrammare...'), {
    target: { value: phrase },
  })
  fireEvent.click(screen.getByRole('button', { name: /Trova gli anagrammi/i }))
}

it('finds anagrams for the typed phrase', async () => {
  await searchFor('Mattia Natali')

  expect(getAnagram).toHaveBeenCalledWith('Mattia Natali', expect.any(Array))
  expect(await screen.findByText('matita latina')).toBeTruthy()
})

it('renders every returned anagram in the results list', async () => {
  const many = Array.from({ length: 50 }, (_, i) => [`parola${i}`, 'altra'])
  getAnagram.mockReturnValueOnce(many)
  await searchFor('Mattia Natali')

  expect(await screen.findByText('50 anagrammi trovati')).toBeTruthy()
  expect(screen.getAllByRole('listitem')).toHaveLength(50)
})

it('copies an anagram to the clipboard when clicked', async () => {
  await searchFor('Mattia Natali')

  fireEvent.click(await screen.findByRole('button', { name: 'matita latina' }))

  expect(writeText).toHaveBeenCalledWith('matita latina')
  expect(await screen.findByRole('button', { name: 'matita latina ✓' })).toBeTruthy()
})
