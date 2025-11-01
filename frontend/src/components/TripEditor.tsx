import React, { useEffect, useRef, useState } from 'react';
import Sortable from 'sortablejs';
import type { Trip, Stop } from './App';
import { StopsList } from './StopsList';

interface Props {
  trip: Trip;
  onBack: () => void;
  onChange: (trip: Trip) => void;
  onAddStop: () => void;
  onUpdateStops: (stops: Stop[]) => void;
}

export const TripEditor: React.FC<Props> = ({ trip, onBack, onChange, onAddStop, onUpdateStops }) => {
  const [submitted, setSubmitted] = useState(!!trip.submitted);
  const [errors, setErrors] = useState<string[]>([]);
  const [saving, setSaving] = useState(false);

  const validate = (): string[] => {
    const errs: string[] = [];

    if (!trip.vehicle || trip.vehicle.trim() === '') errs.push('Vehicle is required.');
    if (!trip.purpose || trip.purpose.trim() === '') errs.push('Purpose is required.');
    if (!trip.driver || trip.driver.trim() === '') errs.push('Driver KTH-ID is required.');

    let lastOdo: number | null = null;
    trip.stops.forEach((s, idx) => {
      const label = `Stop ${idx + 1}`;
      if (!s.location || s.location.trim() === '') errs.push(`${label}: Location is required.`);
      if (!s.odometer || s.odometer.toString().trim() === '') errs.push(`${label}: Odometer is required.`);
      if (!s.errand || s.errand.trim() === '') errs.push(`${label}: Errand is required.`);

      // Odometer numeric check and increasing order
      const odoNum = Number(s.odometer);
      if (s.odometer && Number.isNaN(odoNum)) errs.push(`${label}: Odometer must be a number.`);
      if (!Number.isNaN(odoNum)) {
        if (lastOdo !== null && odoNum <= lastOdo) errs.push(`${label}: Odometer must be greater than previous stop.`);
        lastOdo = odoNum;
      }

      if (s.refueling) {
        if (!s.litre || s.litre.toString().trim() === '') errs.push(`${label}: Litre is required when Refueling.`);
        if (!s.krlitre || s.krlitre.toString().trim() === '') errs.push(`${label}: Kr/litre is required when Refueling.`);
        if (!s.price || s.price.toString().trim() === '') errs.push(`${label}: Price is required when Refueling.`);
      }
    });

    return errs;
  };

  const handleSubmit = () => {
    const validation = validate();
    setErrors(validation);
    if (validation.length > 0) {
      // keep it simple: show alert plus inline errors
      window.alert('Cannot submit — please fix validation errors.');
      return;
    }

    (async () => {
      const ok = window.confirm('Submit? You will not be able to make changes after submitting.');
      if (!ok) return;
      setSaving(true);
      try {
        const res = await fetch(`/api/trips/${trip.id}`, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ submitted: true }) });
        if (!res.ok) {
          const text = await res.text();
          setErrors([text || 'Server rejected submission']);
          setSaving(false);
          return;
        }
        setSubmitted(true);
        onChange({ ...trip, submitted: true });
      } catch (e) {
        setErrors(['Network error while submitting']);
      } finally {
        setSaving(false);
      }
    })();
  };

  const saveTripField = async (patch: Partial<Trip>) => {
    setSaving(true);
    try {
      const res = await fetch(`/api/trips/${trip.id}`, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(patch) });
      if (!res.ok) {
        const text = await res.text();
        setErrors([text || 'Save failed']);
      } else {
        setErrors([]);
        onChange({ ...trip, ...patch });
      }
    } catch (e) {
      setErrors(['Network error while saving']);
    } finally {
      setSaving(false);
    }
  };

  const upsertStop = async (s: Stop) => {
    setSaving(true);
    try {
      const payload = { ...s, trip_id: trip.id } as any;
      const res = await fetch(`/api/stops`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
      if (!res.ok) {
        const text = await res.text();
        setErrors([text || 'Could not save stop']);
        return;
      }
      const data = await res.json();
      if (!s.id && data.id) s.id = data.id;
      setErrors([]);
      const updated = trip.stops.map(st => st.id === s.id ? s : st);
      onUpdateStops(updated);
    } catch (e) {
      setErrors(['Network error while saving stop']);
    } finally {
      setSaving(false);
    }
  };

  const deleteStopRemote = async (id: number) => {
    setSaving(true);
    try {
      const res = await fetch(`/api/stops/${id}`, { method: 'DELETE' });
      if (!res.ok) {
        const text = await res.text();
        setErrors([text || 'Could not delete stop']);
        return;
      }
      setErrors([]);
      const updated = trip.stops.filter(s => s.id !== id);
      onUpdateStops(updated);
    } catch (e) {
      setErrors(['Network error while deleting stop']);
    } finally {
      setSaving(false);
    }
  };
  return (
    <div>
      <div style={{ display: 'flex', alignItems: 'center', marginBottom: '1rem', gap: '.5rem' }}>
        <input
          type="text"
          value={trip.name}
          onChange={e => { onChange({ ...trip, name: e.target.value }); saveTripField({ name: e.target.value }); }}
          style={{ fontSize: '1.2rem', flex: 1 }}
          disabled={submitted || saving}
        />
        <button className="secondary" onClick={onBack}>Back</button>
      </div>
      <div style={{ display: 'flex', flexDirection: 'column', gap: '1rem', marginBottom: '2rem' }}>
        <div style={{ display: 'flex', gap: '1rem' }}>
          <label style={{ flex: 1, fontSize: '.98rem', color: '#333' }}>
            Vehicle
            <select
              value={trip.vehicle || ''}
              onChange={e => { onChange({ ...trip, vehicle: e.target.value }); saveTripField({ vehicle: e.target.value }); }}
              style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
              disabled={submitted}
            >
              <option value="">Choose vehicle</option>
              <option value="CERISE">CERISE</option>
              <option value="Lusen">Lusen</option>
            </select>
          </label>
          <label style={{ flex: 1, fontSize: '.98rem', color: '#333' }}>
            Purpose
            <select
              value={trip.purpose || ''}
              onChange={e => { onChange({ ...trip, purpose: e.target.value }); saveTripField({ purpose: e.target.value }); }}
              style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
              disabled={submitted}
            >
              <option value="">Choose purpose</option>
              <option value="Chapter">Chapter</option>
              <option value="Private">Private</option>
            </select>
          </label>
        </div>
        <label style={{ fontSize: '.98rem', color: '#333' }}>
          Driver KTH-ID
          <input
            type="text"
            value={trip.driver || ''}
            placeholder="kth-id"
            onChange={e => { onChange({ ...trip, driver: e.target.value }); saveTripField({ driver: e.target.value }); }}
            style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
            disabled={submitted}
          />
        </label>
      </div>
  <StopsList
    trip={trip}
    onUpdateStops={(stops) => { onUpdateStops(stops); /* we will save stops individually where needed */ }}
    readOnly={submitted}
    onSaveStop={(s) => upsertStop(s)}
    onDeleteStop={(id) => deleteStopRemote(id)}
  />
      {!submitted && (
        <button className="primary full" onClick={() => { onAddStop(); }} style={{ marginTop: '.5rem' }}>
          {trip.stops.length === 0 ? 'Add Start' : 'Add Stop'}
        </button>
      )}

      <div style={{ display: 'flex', gap: '.5rem', marginTop: '.75rem' }}>
        <button className="danger" onClick={() => { if (!submitted) { onBack(); } else { onBack(); } }}>
          Close
        </button>
        <button className="primary full" onClick={handleSubmit} disabled={submitted || saving} style={{ flex: 1 }}>
          {submitted ? 'Submitted' : (saving ? 'Saving...' : 'Submit')}
        </button>
      </div>
      {errors.length > 0 && (
        <div style={{ marginTop: '.75rem', background: '#ffecec', color: '#900', padding: '.75rem', borderRadius: 6 }}>
          <strong>Errors:</strong>
          <ul style={{ margin: '.5rem 0 0 1rem' }}>
            {errors.map((e, i) => <li key={i}>{e}</li>)}
          </ul>
        </div>
      )}
    </div>
  );
};
