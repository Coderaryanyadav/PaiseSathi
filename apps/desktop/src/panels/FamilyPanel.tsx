import { useState } from 'react';
import { addFamilyProfile, type FamilyProfileDto } from '../api';
import { LANGUAGE_OPTIONS, type LangCode } from '../i18n';


const PersonAvatarIcon = () => (
  <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <circle cx="12" cy="8" r="4" />
    <path d="M4 20c1.5-4 5-6 8-6s6.5 2 8 6" />
  </svg>
);

function parseProfileNameAndRole(raw: string, isActiveSession: boolean): { displayName: string; role: string } {
  const m = raw.match(/^(.*?)\s*\((Self|Spouse|Parent|Child|Sibling|Other)\)\s*$/i);
  if (m) {
    return { displayName: m[1].trim() || raw, role: m[2].charAt(0).toUpperCase() + m[2].slice(1).toLowerCase() };
  }
  return { displayName: raw, role: isActiveSession ? 'Self · Owner' : 'Family' };
}

export function FamilyPanel({
  native,
  profiles,
  activeAccountCount = 0,
  onRefresh,
  onNotice,
}: {
  native: boolean;
  profiles: FamilyProfileDto[];
  activeAccountCount?: number;
  onRefresh: () => Promise<void>;
  onNotice: (msg: string | null) => void;
}) {
  const [showAdd, setShowAdd] = useState(false);
  const [name, setName] = useState('');
  const [relationship, setRelationship] = useState('Spouse');
  const [memberLang, setMemberLang] = useState<LangCode>('en');

  const handleAdd = async () => {
    if (!native) {
      onNotice('Native SQLCipher IPC is not attached in standalone browser preview.');
      return;
    }
    if (!name.trim()) {
      onNotice('Enter a family member name.');
      return;
    }
    try {
      await addFamilyProfile(`${name.trim()} (${relationship})`, memberLang);
      setName('');
      setShowAdd(false);
      onNotice('Family profile created with strict data isolation in SQLCipher.');
      await onRefresh();
    } catch (err) {
      onNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  const langLabel = (code: string) =>
    LANGUAGE_OPTIONS.find((opt) => opt.code === code)?.label ?? code.toUpperCase();

  return (
    <>
      <section className="ps-page-header">
        <div>
          <h2>Family Profiles &amp; Consent</h2>
          <p>Each family member has separate encrypted records. Nothing is shared without explicit consent.</p>
        </div>
        <span className="ps-as-of">{profiles.length} / 6 profiles</span>
      </section>

      <section className="ps-two-col">
        {profiles.map((p) => {
          const { displayName, role } = parseProfileNameAndRole(p.display_name, p.is_active_session);
          return (
            <article key={p.id} className="ps-panel">
              <div className="ps-panel-header">
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.85rem' }}>
                  <div className={p.is_active_session ? 'ps-avatar ps-avatar-active' : 'ps-avatar'}>
                    <PersonAvatarIcon />
                  </div>
                  <div>
                    <div className="ps-row-title" style={{ fontSize: '1.05rem' }}>{displayName}</div>
                    <div className="ps-row-wrap" style={{ marginTop: '0.15rem' }}>
                      <span className="ps-row-meta">{role} · {langLabel(p.preferred_lang)}</span>
                    </div>
                  </div>
                </div>
                <span className="ps-quiet-meta">
                  <span className={p.is_active_session ? 'ps-active-dot' : undefined} aria-hidden="true" />
                  {p.is_active_session ? 'Active' : 'Isolated'}
                </span>
              </div>
              <p className="ps-row-meta ps-divider-top">
                {p.is_active_session
                  ? `${activeAccountCount} linked account${activeAccountCount === 1 ? '' : 's'} · Unlocked session`
                  : 'Separate encrypted profile · Linked account count stays private until unlocked'}
              </p>
            </article>
          );
        })}

        {native && profiles.length < 6 && !showAdd && (
          <button
            type="button"
            className="ps-panel-dashed ps-dashed-center"
            onClick={() => setShowAdd(true)}
          >
            <span className="ps-row-title" style={{ color: 'var(--ps-ink)', fontSize: '0.98rem' }}>
              + Add Family Member
            </span>
            <span className="ps-row-meta">
              Up to 6 isolated profiles on this device
            </span>
          </button>
        )}
      </section>

      {native && showAdd && profiles.length < 6 && (
        <section className="ps-panel">
          <div className="ps-panel-header">
            <h3>Add Family Member</h3>
            <button type="button" className="ps-btn-secondary" onClick={() => setShowAdd(false)}>
              Cancel
            </button>
          </div>
          <div className="ps-field-grid">
            <div>
              <label htmlFor="ps-fam-name" className="ps-label">Member name</label>
              <input id="ps-fam-name" className="ps-input" value={name} onChange={(e) => setName(e.target.value)} placeholder="e.g., Meera Sharma" />
            </div>
            <div>
              <label htmlFor="ps-fam-rel" className="ps-label">Relationship</label>
              <select id="ps-fam-rel" className="ps-input" value={relationship} onChange={(e) => setRelationship(e.target.value)}>
                <option value="Self">Self</option>
                <option value="Spouse">Spouse</option>
                <option value="Parent">Parent</option>
                <option value="Child">Child</option>
                <option value="Other">Other</option>
              </select>
            </div>
            <div>
              <label htmlFor="ps-fam-lang" className="ps-label">Preferred language</label>
              <select id="ps-fam-lang" className="ps-input" value={memberLang} onChange={(e) => setMemberLang(e.target.value as LangCode)}>
                {LANGUAGE_OPTIONS.map((opt) => (
                  <option key={opt.code} value={opt.code}>{opt.label}</option>
                ))}
              </select>
            </div>
          </div>
          <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
            <button type="button" className="ps-btn-primary" onClick={() => void handleAdd()}>
              Save Family Member
            </button>
          </div>
        </section>
      )}
    </>
  );
}
