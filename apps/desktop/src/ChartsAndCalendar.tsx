import { useMemo, useState, type FormEvent } from 'react';
import { formatPaiseInr, parseRupeesToPaise, type ReminderDto, type StoredTransactionDto } from './api';
import { formatShortMonthOnly, localIso, occursInMonth } from './dateUtils';

const CATEGORY_COLORS = ['#124734', '#2c6b54', '#1d4f7a', '#7c6230', '#a8322d', '#5c6660'];

export function CategoryBarChart({ txns }: { txns: StoredTransactionDto[] }) {
  const { rows, total } = useMemo(() => {
    const map = new Map<string, number>();
    let sum = 0;
    for (const t of txns) {
      if (t.amount_paise < 0 && !t.is_transfer_excluded) {
        const cat = (t.category && t.category.trim()) || 'Other';
        const label = cat.charAt(0).toUpperCase() + cat.slice(1);
        const abs = Math.abs(t.amount_paise);
        map.set(label, (map.get(label) ?? 0) + abs);
        sum += abs;
      }
    }
    const sorted = Array.from(map.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 6);
    return { rows: sorted, total: sum };
  }, [txns]);

  if (rows.length === 0) {
    return <p className="ps-meta-label">No expense transactions recorded in this period.</p>;
  }
  const maxVal = Math.max(...rows.map((r) => r[1]), 1);

  return (
    <div className="ps-bar-list">
      {rows.map(([label, paise], idx) => {
        const barPct = Math.round((paise * 100) / maxVal);
        const share = total > 0 ? Math.round((paise * 100) / total) : 0;
        const barColor = CATEGORY_COLORS[idx % CATEGORY_COLORS.length];
        return (
          <div key={label}>
            <div className="ps-kpi-row" style={{ fontSize: '0.88rem', marginBottom: '0.28rem' }}>
              <span className="ps-row-title ps-cat-label">
                <span aria-hidden="true" className="ps-cat-swatch" style={{ background: barColor }} />
                {label}
              </span>
              <span className="ps-row-amount ps-money-out">
                {formatPaiseInr(paise)} <span className="ps-row-meta">({share}%)</span>
              </span>
            </div>
            <div className="ps-bar-track">
              <div className="ps-bar-fill" style={{ width: `${barPct}%`, background: barColor }} />
            </div>
          </div>
        );
      })}
      <div className="ps-kpi-row ps-divider-top" style={{ fontSize: '0.85rem' }}>
        <span className="ps-meta-label">Total spending (own transfers excluded)</span>
        <span className="ps-row-amount ps-money-out">{formatPaiseInr(total)}</span>
      </div>
    </div>
  );
}

function formatCompactInr(paise: number): string {
  const rupees = Math.round(paise / 100);
  if (rupees >= 100_000) return `₹${(rupees / 100_000).toFixed(rupees % 100_000 === 0 ? 0 : 1)}L`;
  if (rupees >= 1_000) return `₹${Math.round(rupees / 1_000)}k`;
  return `₹${rupees}`;
}

const shortMonthOnly = formatShortMonthOnly;

export function MonthlyTrendChart({ txns, maxMonths = 6 }: { txns: StoredTransactionDto[]; maxMonths?: number }) {
  const [hoveredYm, setHoveredYm] = useState<string | null>(null);

  const months = useMemo(() => {
    const map = new Map<string, { inP: number; outP: number }>();
    for (const t of txns) {
      if (t.is_transfer_excluded) continue;
      const ym = t.txn_date.slice(0, 7);
      if (!/^\d{4}-\d{2}$/.test(ym)) continue;
      const cur = map.get(ym) ?? { inP: 0, outP: 0 };
      if (t.amount_paise >= 0) cur.inP += t.amount_paise;
      else cur.outP += Math.abs(t.amount_paise);
      map.set(ym, cur);
    }
    return Array.from(map.entries())
      .sort((a, b) => a[0].localeCompare(b[0]))
      .slice(-maxMonths);
  }, [txns, maxMonths]);

  if (months.length === 0) {
    return <p className="ps-meta-label">No monthly history yet in this period.</p>;
  }

  const rawMax = Math.max(...months.flatMap(([, v]) => [v.inP, v.outP]), 100);
  // Round Y-axis max up to a clean figure
  const stepRupees = rawMax >= 10_000_000 ? 50_000 : rawMax >= 2_000_000 ? 25_000 : 10_000;
  const maxRupees = Math.ceil((rawMax / 100) / stepRupees) * stepRupees;
  const maxVal = Math.max(maxRupees * 100, 100);

  const w = 540;
  const h = 210;
  const padL = 48;
  const padR = 12;
  const padT = 16;
  const padB = 34;
  const plotW = w - padL - padR;
  const plotH = h - padB - padT;
  const baseY = padT + plotH;
  const groupW = plotW / months.length;

  const yTicks = [0, 0.5, 1];
  const yearsSet = Array.from(new Set(months.map(([ym]) => ym.slice(0, 4))));
  const yearSuffix = yearsSet.join('–');

  const hoveredEntry = hoveredYm ? months.find(([ym]) => ym === hoveredYm) : months[months.length - 1];
  const hovData = hoveredEntry ? hoveredEntry[1] : null;
  const hovNet = hovData ? hovData.inP - hovData.outP : 0;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', flex: 1, justifyContent: 'space-between', gap: '0.65rem' }}>
      <svg viewBox={`0 0 ${w} ${h}`} width="100%" role="img" aria-label="Income vs Spending Trend chart">
        {yTicks.map((ratio) => {
          const y = baseY - ratio * plotH;
          const label = formatCompactInr(Math.round(maxVal * ratio));
          return (
            <g key={ratio}>
              <line
                x1={padL}
                y1={y}
                x2={w - padR}
                y2={y}
                stroke={ratio === 0 ? '#d4cfc5' : '#ece7de'}
                strokeWidth={1}
                strokeDasharray={ratio === 0 ? undefined : '4 4'}
              />
              <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="11" fill="#6b736e">
                {label}
              </text>
            </g>
          );
        })}

        {months.map(([ym, v], i) => {
          const cx = padL + i * groupW + groupW / 2;
          const barW = Math.min(26, Math.max(12, groupW * 0.28));
          const gap = 5;
          const inH = v.inP > 0 ? Math.max(3, (v.inP / maxVal) * plotH) : 0;
          const outH = v.outP > 0 ? Math.max(3, (v.outP / maxVal) * plotH) : 0;
          const isHov = hoveredEntry?.[0] === ym;
          return (
            <g
              key={ym}
              style={{ cursor: 'pointer' }}
              onMouseEnter={() => setHoveredYm(ym)}
              onMouseLeave={() => setHoveredYm(null)}
            >
              <rect
                x={padL + i * groupW + 2}
                y={padT}
                width={groupW - 4}
                height={plotH}
                rx={4}
                fill={isHov ? 'rgba(24, 32, 28, 0.035)' : 'transparent'}
              />
              <rect x={cx - barW - gap / 2} y={baseY - inH} width={barW} height={inH} rx={4} fill="#2d7a5e" />
              <rect x={cx + gap / 2} y={baseY - outH} width={barW} height={outH} rx={4} fill="#c0605a" />
              <text
                x={cx}
                y={h - 12}
                textAnchor="middle"
                fontSize="11.5"
                fontWeight={isHov ? '700' : '500'}
                fill={isHov ? '#18201c' : '#5e6661'}
              >
                {shortMonthOnly(ym)}
              </text>
            </g>
          );
        })}
      </svg>

      {hoveredEntry && hovData && (
        <div
          className="ps-kpi-row ps-divider-top"
          style={{ fontSize: '0.82rem', flexWrap: 'wrap', gap: '0.6rem' }}
        >
          <span className="ps-row-title">
            {shortMonthOnly(hoveredEntry[0])} {hoveredEntry[0].slice(0, 4)}
          </span>
          <div className="ps-row-wrap" style={{ gap: '0.9rem' }}>
            <span className="ps-money-in">In +{formatPaiseInr(hovData.inP)}</span>
            <span className="ps-money-out">Out -{formatPaiseInr(hovData.outP)}</span>
            <span className={hovNet >= 0 ? 'ps-text-savings' : 'ps-text-shortfall'} style={{ fontWeight: 700 }}>
              Net {hovNet >= 0 ? '+' : '-'}{formatPaiseInr(Math.abs(hovNet))}
            </span>
          </div>
        </div>
      )}

      <div className="ps-kpi-row" style={{ fontSize: '0.78rem' }}>
        <div className="ps-legend">
          <span style={{ color: '#2d7a5e' }}>■ Money In</span>
          <span style={{ color: '#c0605a' }}>■ Money Out</span>
        </div>
        <span className="ps-meta-label">{yearSuffix}</span>
      </div>
    </div>
  );
}

type CalendarFilter = 'upcoming' | 'day' | '30' | '60' | '90' | 'done' | 'all';

export function InteractiveCalendar({
  native,
  reminders,
  onAddReminder,
  onToggleReminder,
  onNotice,
}: {
  native: boolean;
  reminders: ReminderDto[];
  onAddReminder: (req: { title: string; due_date: string; amount_paise: number | null; recurrence: string | null }) => Promise<void>;
  onToggleReminder: (reminderId: string) => Promise<void>;
  onNotice: (msg: string | null) => void;
}) {
  const now = useMemo(() => new Date(), []);
  const todayIso = localIso(now);

  const [monthOffset, setMonthOffset] = useState(0);
  const [selectedDate, setSelectedDate] = useState<string>(todayIso);
  const [filter, setFilter] = useState<CalendarFilter>('upcoming');
  const [showAddForm, setShowAddForm] = useState(false);

  const [title, setTitle] = useState('');
  const [dueDate, setDueDate] = useState(todayIso);
  const [amount, setAmount] = useState('');
  const [repeat, setRepeat] = useState<'none' | 'monthly' | 'quarterly' | 'yearly'>('none');
  const [saving, setSaving] = useState(false);

  const viewDate = new Date(now.getFullYear(), now.getMonth() + monthOffset, 1);
  const year = viewDate.getFullYear();
  const month = viewDate.getMonth();
  const monthLabel = viewDate.toLocaleDateString('en-IN', { month: 'long', year: 'numeric' });
  const firstDow = new Date(year, month, 1).getDay();
  const daysInMonth = new Date(year, month + 1, 0).getDate();

  // Map each day in the viewed month to its reminders (including projected recurring items)
  const { byDay, monthUnpaidCount, monthUnpaidPaise, monthOverdueCount } = useMemo(() => {
    const map = new Map<number, ReminderDto[]>();
    let unpaid = 0;
    let unpaidPaise = 0;
    let overdue = 0;

    for (const r of reminders) {
      const dom = occursInMonth(r, year, month, daysInMonth);
      if (dom === null) continue;
      const list = map.get(dom) ?? [];
      list.push(r);
      map.set(dom, list);
      const cellIso = `${year}-${String(month + 1).padStart(2, '0')}-${String(dom).padStart(2, '0')}`;
      const isOriginal = r.due_date === cellIso;
      if (r.status !== 'done' || !isOriginal) {
        unpaid += 1;
        unpaidPaise += Math.max(0, r.amount_paise ?? 0);
        if (cellIso < todayIso) overdue += 1;
      }
    }
    return { byDay: map, monthUnpaidCount: unpaid, monthUnpaidPaise: unpaidPaise, monthOverdueCount: overdue };
  }, [reminders, year, month, daysInMonth, todayIso]);

  const cells: (number | null)[] = [];
  for (let i = 0; i < firstDow; i++) cells.push(null);
  for (let d = 1; d <= daysInMonth; d++) cells.push(d);

  const selectDay = (iso: string) => {
    setSelectedDate(iso);
    setDueDate(iso);
    setFilter('day');
  };

  const jumpToReminder = (r: ReminderDto) => {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(r.due_date)) return;
    const ry = Number(r.due_date.slice(0, 4));
    const rm = Number(r.due_date.slice(5, 7)) - 1;
    setMonthOffset((ry - now.getFullYear()) * 12 + (rm - now.getMonth()));
    setSelectedDate(r.due_date);
    setDueDate(r.due_date);
  };

  const filteredReminders = useMemo(() => {
    const sorted = [...reminders].sort((a, b) => a.due_date.localeCompare(b.due_date));
    const addDaysIso = (days: number) => {
      const d = new Date(now);
      d.setDate(now.getDate() + days);
      return localIso(d);
    };

    if (filter === 'done') return sorted.filter((r) => r.status === 'done');
    if (filter === 'all') return sorted;
    if (filter === 'day') {
      const selY = Number(selectedDate.slice(0, 4));
      const selM = Number(selectedDate.slice(5, 7)) - 1;
      const selD = Number(selectedDate.slice(8, 10));
      const dim = new Date(selY, selM + 1, 0).getDate();
      return sorted.filter((r) => occursInMonth(r, selY, selM, dim) === selD);
    }
    if (filter === '30' || filter === '60' || filter === '90') {
      const maxIso = addDaysIso(Number(filter));
      return sorted.filter((r) => r.status !== 'done' && r.due_date <= maxIso);
    }
    // upcoming
    return sorted.filter((r) => r.status !== 'done');
  }, [reminders, filter, selectedDate, now]);

  const handleSubmit = async (e?: FormEvent) => {
    if (e) e.preventDefault();
    if (!native) {
      onNotice('Native SQLCipher IPC is not attached in standalone browser preview.');
      return;
    }
    if (!title.trim() || !dueDate.trim()) {
      onNotice('Enter both a reminder title and a due date.');
      return;
    }
    let paise: number | null = null;
    if (amount.trim()) {
      paise = parseRupeesToPaise(amount);
      if (paise === null) {
        onNotice('Enter a valid amount in rupees (up to 2 decimal places).');
        return;
      }
    }
    setSaving(true);
    try {
      await onAddReminder({
        title: title.trim(),
        due_date: dueDate.trim(),
        amount_paise: paise,
        recurrence: repeat === 'none' ? null : repeat,
      });
      setTitle('');
      setAmount('');
      setRepeat('none');
      setShowAddForm(false);
    } finally {
      setSaving(false);
    }
  };

  const selectedLabel = useMemo(() => {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(selectedDate)) return selectedDate;
    const d = new Date(
      Number(selectedDate.slice(0, 4)),
      Number(selectedDate.slice(5, 7)) - 1,
      Number(selectedDate.slice(8, 10))
    );
    return d.toLocaleDateString('en-IN', { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' });
  }, [selectedDate]);

  return (
    <section className="ps-split-calendar">
      {/* Left 60%: Interactive Monthly Grid */}
      <article className="ps-panel">
        <div className="ps-panel-header">
          <div>
            <h3>{monthLabel}</h3>
            <p className="ps-row-meta">
              {monthUnpaidCount} unpaid · <span className="ps-row-amount">{formatPaiseInr(monthUnpaidPaise)}</span> due
              {monthOverdueCount > 0 && (
                <span className="ps-money-out" style={{ fontWeight: 700 }}> · {monthOverdueCount} overdue</span>
              )}
            </p>
          </div>
          <div className="ps-choice-group">
            <button
              type="button"
              className="ps-btn-secondary ps-cal-nav-btn"
              aria-label="Previous month"
              onClick={() => setMonthOffset((m) => m - 1)}
            >
              &lt;
            </button>
            <button
              type="button"
              className="ps-btn-secondary ps-cal-nav-btn"
              onClick={() => {
                setMonthOffset(0);
                setSelectedDate(todayIso);
                setDueDate(todayIso);
              }}
            >
              Today
            </button>
            <button
              type="button"
              className="ps-btn-secondary ps-cal-nav-btn"
              aria-label="Next month"
              onClick={() => setMonthOffset((m) => m + 1)}
            >
              &gt;
            </button>
          </div>
        </div>

        <div className="ps-cal-grid" role="grid" aria-label={`Calendar for ${monthLabel}`}>
          {['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'].map((d) => (
            <div key={d} className="ps-cal-dow" role="columnheader">
              {d}
            </div>
          ))}
          {cells.map((d, idx) => {
            if (d === null) return <div key={`e-${idx}`} />;
            const cellIso = `${year}-${String(month + 1).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
            const isToday = cellIso === todayIso;
            const isSelected = cellIso === selectedDate;
            const dayItems = byDay.get(d) ?? [];
            const hasUnpaid = dayItems.some((r) => r.status !== 'done' || r.due_date !== cellIso);
            const hasOverdue = hasUnpaid && cellIso < todayIso;
            const hasDone = dayItems.some((r) => r.status === 'done' && r.due_date === cellIso);

            let cls = 'ps-cal-day';
            if (isToday) cls += ' ps-cal-today';
            else if (hasOverdue) cls += ' ps-cal-has-overdue';
            else if (hasUnpaid) cls += ' ps-cal-has-event';
            if (isSelected) cls += ' ps-cal-selected';

            const tip = dayItems.length > 0
              ? `${d} ${monthLabel}: ${dayItems.map((r) => r.title).join(', ')}`
              : `Select ${d} ${monthLabel}`;

            return (
              <button
                key={d}
                type="button"
                className={cls}
                aria-label={tip}
                aria-pressed={isSelected}
                title={tip}
                onClick={() => selectDay(cellIso)}
              >
                <span className="ps-cal-num">{d}</span>
                <span className="ps-cal-dots" aria-hidden="true">
                  {hasUnpaid && <span className={isToday ? 'ps-cal-dot ps-cal-dot-today' : 'ps-cal-dot'} />}
                  {hasDone && <span className={`ps-cal-dot ${isToday ? 'ps-cal-dot-today' : 'ps-cal-dot-done'}`} />}
                  {dayItems.length > 1 && (
                    <span style={{ fontSize: '0.62rem', fontWeight: 700, opacity: 0.85 }}>+{dayItems.length - 1}</span>
                  )}
                </span>
              </button>
            );
          })}
        </div>

        <div className="ps-kpi-row" style={{ borderTop: '1px solid var(--ps-outline)', paddingTop: '0.65rem', flexWrap: 'wrap' }}>
          <div className="ps-choice-group" style={{ fontSize: '0.78rem', gap: '0.85rem' }}>
            <span style={{ color: 'var(--ps-money-out)', fontWeight: 600 }}>● Unpaid / Overdue</span>
            <span style={{ color: 'var(--ps-money-in)', fontWeight: 600 }}>● Paid / Done</span>
            <span style={{ color: 'var(--ps-primary)', fontWeight: 600 }}>■ Today</span>
          </div>
          {native && (
            <button
              type="button"
              className="ps-btn-link"
              onClick={() => {
                setDueDate(selectedDate);
                setShowAddForm(true);
              }}
            >
              + Add on {selectedLabel}
            </button>
          )}
        </div>
      </article>

      {/* Right 40%: Filterable Schedule + Inline Add Form */}
      <article className="ps-panel">
        <div className="ps-panel-header">
          <h3>Upcoming Payments &amp; Reminders</h3>
          {native && (
            <button
              type="button"
              className={showAddForm ? 'ps-btn-secondary' : 'ps-btn-primary'}
              onClick={() => {
                if (!showAddForm) setDueDate(selectedDate);
                setShowAddForm((s) => !s);
              }}
            >
              {showAddForm ? 'Cancel' : '+ Add Reminder'}
            </button>
          )}
        </div>

        {native && showAddForm && (
          <form
            className="ps-panel-subtle"
            style={{ display: 'flex', flexDirection: 'column', gap: '0.65rem' }}
            onSubmit={(e) => void handleSubmit(e)}
          >
            <input
              className="ps-input"
              autoFocus
              placeholder="Reminder title (e.g., LIC Premium, Home EMI)"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
            />
            <div className="ps-field-grid-2">
              <input className="ps-input" type="date" aria-label="Due date" value={dueDate} onChange={(e) => setDueDate(e.target.value)} />
              <input className="ps-input" placeholder="Amount (₹, optional)" value={amount} onChange={(e) => setAmount(e.target.value)} />
            </div>
            <select className="ps-input" aria-label="Repeat frequency" value={repeat} onChange={(e) => setRepeat(e.target.value as 'none' | 'monthly' | 'quarterly' | 'yearly')}>
              <option value="none">One-time</option>
              <option value="monthly">Repeat Monthly</option>
              <option value="quarterly">Repeat Quarterly</option>
              <option value="yearly">Repeat Yearly</option>
            </select>
            <button type="submit" className="ps-btn-primary" disabled={saving}>
              {saving ? 'Saving…' : 'Save Reminder'}
            </button>
          </form>
        )}

        <div className="ps-segmented" role="tablist" aria-label="Filter reminders">
          {(
            [
              ['upcoming', 'Upcoming'],
              ['day', 'Selected Day'],
              ['done', 'Completed'],
            ] as [CalendarFilter, string][]
          ).map(([key, label]) => (
            <button
              key={key}
              type="button"
              className="ps-segmented-btn"
              aria-pressed={filter === key}
              onClick={() => setFilter(key)}
            >
              {label}
            </button>
          ))}
        </div>

        {filter === 'day' && (
          <p className="ps-row-meta" style={{ margin: 0 }}>
            Showing reminders for <strong>{selectedLabel}</strong>.
          </p>
        )}

        {filteredReminders.length === 0 ? (
          <p className="ps-meta-label">
            {filter === 'day'
              ? `Nothing scheduled for ${selectedLabel}. Click "+ Add Reminder" to schedule one.`
              : filter === 'done'
                ? 'No completed reminders yet.'
                : 'No upcoming payments match this filter.'}
          </p>
        ) : (
          <ul className="ps-list">
            {filteredReminders.map((r) => {
              const isDone = r.status === 'done';
              const isOverdue = !isDone && r.due_date < todayIso;
              const isDueToday = !isDone && r.due_date === todayIso;
              return (
                <li key={r.id} className="ps-list-row">
                  <button
                    type="button"
                    className="ps-cal-item-btn"
                    onClick={() => jumpToReminder(r)}
                    title="Jump to this date on the calendar"
                  >
                    <div className="ps-row-title" style={isDone ? { textDecoration: 'line-through', opacity: 0.7 } : undefined}>
                      {r.title}
                    </div>
                    <div className="ps-row-wrap" style={{ marginTop: '0.2rem' }}>
                      <span className="ps-row-meta">{r.due_date}</span>
                      {r.amount_paise !== null && r.amount_paise > 0 && (
                        <span className="ps-row-amount" style={{ fontSize: '0.84rem' }}>
                          {formatPaiseInr(r.amount_paise)}
                        </span>
                      )}
                      {isOverdue && <span className="ps-badge ps-badge-out">Overdue</span>}
                      {isDueToday && <span className="ps-badge ps-badge-warn">Due Today</span>}
                      {isDone && <span className="ps-badge">Done</span>}
                      {r.recurrence && <span className="ps-badge ps-badge-neutral">{r.recurrence}</span>}
                    </div>
                  </button>
                  {native && (
                    <button
                      type="button"
                      className="ps-btn-secondary ps-cal-action-btn"
                      onClick={() => void onToggleReminder(r.id)}
                    >
                      {isDone ? 'Undo' : 'Mark Done'}
                    </button>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </article>
    </section>
  );
}

export function MiniCalendarGrid({ reminders }: { reminders: ReminderDto[] }) {
  return (
    <InteractiveCalendar
      native={false}
      reminders={reminders}
      onAddReminder={async () => {}}
      onToggleReminder={async () => {}}
      onNotice={() => {}}
    />
  );
}
