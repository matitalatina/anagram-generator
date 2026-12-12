import { get_anagram } from 'anagram';
import React, { useEffect, useRef, useState } from 'react';
import styled from 'styled-components';
import Button from '../atoms/Button';
import Input from '../atoms/Input';
import Link from '../atoms/Link';
import ParticlesBackground from '../atoms/ParticlesBackground';
import Small from '../atoms/Small';
import PageTemplate from '../templates/PageTemplate';

const SpacedInput = styled(Input)`
  margin: 32px 0;
`;

const SpacedButton = styled(Button)`
  margin: 0 0 16px 0;
`;

const ResultsHeader = styled(Small)`
  display: block;
  margin-bottom: 8px;
  text-transform: uppercase;
  letter-spacing: 0.1em;
`;

const Results = styled.ul`
  display: grid;
  grid-template-columns: 1fr;
  gap: 8px;
  width: 100%;
  max-width: 700px;
  max-height: 40vh;
  overflow-y: auto;
  margin: 0;
  padding: 4px 12px 12px;
  list-style: none;
  box-sizing: border-box;
  scrollbar-width: thin;
  scrollbar-color: rgba(255, 255, 255, 0.3) transparent;

  &::-webkit-scrollbar {
    width: 8px;
  }

  &::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.3);
    border-radius: 4px;
  }

  &::-webkit-scrollbar-track {
    background: transparent;
  }

  @media screen and (min-width: 720px) {
    grid-template-columns: 1fr 1fr;
  }
`;

const Result = styled.li`
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.2);
  transition: background-color 0.2s, border-color 0.2s;

  &:hover {
    background: rgba(255, 255, 255, 0.08);
    border-color: rgba(255, 255, 255, 0.4);
  }
`;

const ResultButton = styled.button`
  width: 100%;
  padding: 8px 12px;
  border: none;
  background: transparent;
  color: inherit;
  font-family: inherit;
  font-size: 0.9rem;
  text-align: center;
  cursor: pointer;

  &:focus-visible {
    outline: 2px solid currentColor;
    outline-offset: -2px;
    border-radius: 8px;
  }
`;

interface IAnagramFound {
  original: string,
  anagrams: string[][],
}

const AnagramPage: React.FunctionComponent = () => {
  const [anagrams, setAnagrams] = useState<IAnagramFound>({ original: '', anagrams: [] });
  const [input, setInput] = useState<string>('');
  const [dictionary, setDictionary] = useState<string[]>([]);
  const [copied, setCopied] = useState<number | null>(null);
  const resultsRef = useRef<HTMLUListElement>(null);
  useEffect(() => {
    fetch('assets/110000_parole_italiane_con_nomi_propri.txt')
      .then(res => res.text())
      .then(txt => setDictionary(txt.split('\n').filter(x => x.length > 4)));
  }, [])
  useEffect(() => {
    setCopied(null);
    if (resultsRef.current) {
      resultsRef.current.scrollTop = 0;
    }
  }, [anagrams]);

  const copy = (text: string, index: number) => {
    navigator.clipboard?.writeText(text).then(() => setCopied(index));
  };

  return (
    <PageTemplate
      header={null}
      footer={
        <Small transparent centered>
          Creato con <span role="img" aria-label="Heart" aria-labelledby="">❤️</span> da <Link href="https://www.mattianatali.it" target="_blank">Mattia Natali</Link> · <Link href="https://github.com/matitalatina/anagram-generator" target="_blank">Codice sorgente</Link>
        </Small>
      }
      contentCentered
    >
      <form onSubmit={(event) => {event.preventDefault(); onNewAnagram(setAnagrams)(input, dictionary)}}>
      <SpacedInput type="text" value={input} onChange={(event) => setInput(event.target.value)} placeholder="Frase da anagrammare..."></SpacedInput>
      </form>
      {dictionary && <SpacedButton type="button" onClick={() => onNewAnagram(setAnagrams)(input, dictionary)}>Trova {anagrams.original ? 'altri' : 'gli'} anagrammi</SpacedButton>}
      {anagrams.anagrams.length > 0 && (
        <>
          <ResultsHeader transparent centered>
            {anagrams.anagrams.length} {anagrams.anagrams.length === 1 ? 'anagramma trovato' : 'anagrammi trovati'}
          </ResultsHeader>
          <Results ref={resultsRef}>
            {anagrams.anagrams.map((w, i) => {
              const text = w.join(' ');
              return (
                <Result key={i}>
                  <ResultButton
                    type="button"
                    title="Copia negli appunti"
                    onClick={() => copy(text, i)}
                  >
                    {text}{copied === i ? ' ✓' : ''}
                  </ResultButton>
                </Result>
              );
            })}
          </Results>
        </>
      )}
      <ParticlesBackground />
    </PageTemplate>
  );
}

function onNewAnagram(setAnagrams: React.Dispatch<React.SetStateAction<IAnagramFound>>) {
  return (phrase: string, dictionary: string[]) => {
    setAnagrams({
      original: phrase,
      anagrams: getAnagrams(phrase, dictionary),
    });
  };
}

function getAnagrams(phrase: string, dictionary: string[]): string[][] {
  return get_anagram(phrase, dictionary);
}
export default AnagramPage;
