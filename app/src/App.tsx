// Root React view for the OmniLink M0 desktop shell.

import { useState } from 'react';
import { MESSAGES, type Locale } from './i18n/messages';
import './App.css';

export function App() {
  const [locale, setLocale] = useState<Locale>('vi');
  const copy = MESSAGES[locale];

  return (
    <main className="shell">
      <header className="shell-header">
        <div className="brand">
          <span className="brand-mark" aria-hidden="true">
            OL
          </span>
          <div>
            <h1>{copy.title}</h1>
            <span className="badge">{copy.badge}</span>
          </div>
        </div>

        <div className="locale-switch" role="group" aria-label={copy.languageLabel}>
          <button
            type="button"
            className={locale === 'vi' ? 'locale-btn active' : 'locale-btn'}
            aria-pressed={locale === 'vi'}
            onClick={() => setLocale('vi')}
          >
            VI
          </button>
          <button
            type="button"
            className={locale === 'en' ? 'locale-btn active' : 'locale-btn'}
            aria-pressed={locale === 'en'}
            onClick={() => setLocale('en')}
          >
            EN
          </button>
        </div>
      </header>

      <section className="hero">
        <p className="subtitle">{copy.subtitle}</p>
      </section>

      <section className="status-section" aria-labelledby="status-heading">
        <h2 id="status-heading" className="section-title">
          {copy.statusHeading}
        </h2>
        <div className="card-grid">
          {copy.cards.map((card) => (
            <article key={card.label} className="status-card">
              <p className="card-label">{card.label}</p>
              <p className="card-value">{card.value}</p>
              <p className="card-detail">{card.detail}</p>
            </article>
          ))}
        </div>
      </section>

      <footer className="shell-footer">
        <p>{copy.footerNote}</p>
      </footer>
    </main>
  );
}

export default App;
