import React from 'react'
import styled, { css } from 'styled-components'
import theme from '../../themes/default'
import { NavLink } from 'react-router-dom'

const styles = css`
  font-family: ${theme.fonts.primary};
  text-decoration: none;
  font-weight: 500;
  color: ${theme.palette.foreground[0]};

  &:hover {
    text-decoration: underline;
  }
`

const StyledNavLink = styled(NavLink)`${styles}`

const Anchor = styled.a`${styles}`

export type LinkProps = {
  to?: string,
  href?: string,
  target?: string,
  children?: React.ReactNode,
}

const Link = ({ to, ...props }: LinkProps) => {
  if (to) {
    return <StyledNavLink to={to} {...props} />
  }
  return <Anchor {...props} />
}

export default Link
