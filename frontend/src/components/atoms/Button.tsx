import React from 'react'
import styled, { css } from 'styled-components'
import theme from '../../themes/default'
import Link, { LinkProps } from './Link'

const ifProp = (prop: string, ifTrue: string, ifFalse: string) =>
  (props: { [key: string]: any }) => props[prop] ? ifTrue : ifFalse

const styles = css`
  display: inline-flex;
  font-family: ${theme.fonts.primary};
  align-items: center;
  white-space: nowrap;
  font-size: ${theme.fonts.sizes.normal};
  border: 0.0625em solid ${theme.palette.foreground[0]};
  height: 2.5em;
  justify-content: center;
  text-decoration: none;
  cursor: ${ifProp('disabled', 'default', 'pointer')};
  appearance: none;
  padding: 0 1em;
  border-radius: 0.125em;
  box-sizing: border-box;
  pointer-events: ${ifProp('disabled', 'none', 'auto')};
  transition: background-color 250ms ease-out, color 250ms ease-out, border-color 250ms ease-out;
  background-color: ${theme.palette.background[0]};
  color: ${theme.palette.foreground[0]};

  &:hover, &:active {
    background-color: ${theme.palette.foreground[0]};
    color: ${theme.palette.background[0]};
  }

  &:focus {
    outline: none
  }
`

type ButtonProps = LinkProps & {
  type?: 'button' | 'submit' | 'reset',
  disabled?: boolean,
  transparent?: boolean,
  reverse?: boolean,
  palette?: string,
  height?: string,
  className?: string,
  onClick?: (event: React.MouseEvent) => void,
}

const StyledLink = styled(({
  disabled, transparent, reverse, palette, height, theme, ...props
}: ButtonProps & { theme?: unknown }) => <Link {...props} />)`${styles}`

const Anchor = styled.a`${styles}`
const StyledButton = styled.button`${styles}`

const Button: React.FC<ButtonProps> = ({ type = 'button', ...props }) => {
  if (props.to) {
    return <StyledLink {...props} />
  } else if (props.href) {
    return <Anchor {...props} />
  }
  return <StyledButton {...props} type={type} />
}

export default Button
