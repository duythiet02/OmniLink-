// Component tests for the OmniLink M0 desktop shell.

import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from './App';

describe('App', () => {
  it('renders the OmniLink title and switches locale cleanly', () => {
    render(<App />);

    expect(screen.getByRole('heading', { level: 1, name: 'OmniLink' })).toBeInTheDocument();
    expect(screen.getByText('M0 · Nền móng')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'EN' }));
    expect(screen.getByText('M0 · Foundation')).toBeInTheDocument();
  });
});
