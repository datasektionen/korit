import React, { useEffect, useRef } from 'react';
import Sortable from 'sortablejs';
import type { SortableEvent } from 'sortablejs';
import type { Trip, Stop } from './App';

interface Props {
  trip: Trip;
  onUpdateStops: (stops: Stop[]) => void;
  readOnly?: boolean;
  onSaveStop?: (stop: Stop) => void;
  onDeleteStop?: (id: number) => void;
}

export const StopsList: React.FC<Props> = ({ trip, onUpdateStops, readOnly = false, onSaveStop, onDeleteStop }) => {
  const listRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!listRef.current) return;
    if (readOnly) return;
    const sortable = Sortable.create(listRef.current, {
      handle: '.drag-handle',
      animation: 150,
  onEnd: (evt: any) => {
        const newOrder = [...trip.stops];
        const [moved] = newOrder.splice(evt.oldIndex!, 1);
        newOrder.splice(evt.newIndex!, 0, moved);
        onUpdateStops(newOrder);
      }
    });
    return () => sortable.destroy();
  }, [trip.stops, onUpdateStops]);

  return (
    <div ref={listRef} className="stops">
      {trip.stops.map((stop, idx) => (
        <div key={stop.id} className="stop">
          <div className="stop-header" onClick={() => {
            if (readOnly) return;
            const updated = trip.stops.map(s => s.id === stop.id ? { ...s, open: !s.open } : s);
            onUpdateStops(updated);
          }}>
            <span className="drag-handle" style={{ fontSize: '1.3rem', color: '#007bff' }}>☰</span>
            <span style={{ marginLeft: '1rem', color: '#111', fontSize: '1.08rem', fontWeight: 600 }}>{stop.location}</span>
            <span style={{ fontWeight: 600, fontSize: '1.1rem', color: '#888' }}>Stop {idx + 1}</span>
          </div>
          {stop.open && (
            <div className="stop-content" style={{ position: 'relative', paddingBottom: '2.5rem' }}>
              <div style={{ display: 'flex', flexDirection: 'column', gap: '1rem', marginBottom: '1rem' }}>
                <label style={{ display: 'flex', flexDirection: 'column', fontSize: '.95rem', color: '#333' }}>
                  Location
                  <input
                    type="text"
                    value={stop.location}
                    onChange={e => {
                      if (readOnly) return;
                      const updated = trip.stops.map(s => s.id === stop.id ? { ...s, location: e.target.value } : s);
                      onUpdateStops(updated);
                      onSaveStop && onSaveStop({ ...stop, location: e.target.value });
                    }}
                    placeholder="Location"
                    list="location-suggestions"
                    style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff' }}
                    disabled={readOnly}
                  />
                  <datalist id="location-suggestions">
                    <option value="META" />
                  </datalist>
                </label>
                <label style={{ display: 'flex', flexDirection: 'column', fontSize: '.95rem', color: '#333' }}>
                  Odometer
                  <input
                    type="number"
                    value={stop.odometer}
                    onChange={e => {
                      if (readOnly) return;
                      const updated = trip.stops.map(s => s.id === stop.id ? { ...s, odometer: e.target.value } : s);
                      onUpdateStops(updated);
                      onSaveStop && onSaveStop({ ...stop, odometer: e.target.value });
                    }}
                    placeholder="the number on the dashboard (km)"
                    style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff' }}
                    disabled={readOnly}
                  />
                </label>
                <label style={{ display: 'flex', flexDirection: 'column', fontSize: '.95rem', color: '#333' }}>
                  Errand
                  <input
                    type="text"
                    value={stop.errand}
                    onChange={e => {
                      if (readOnly) return;
                      const updated = trip.stops.map(s => s.id === stop.id ? { ...s, errand: e.target.value } : s);
                      onUpdateStops(updated);
                      onSaveStop && onSaveStop({ ...stop, errand: e.target.value });
                    }}
                    placeholder="what the car was used for"
                    style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff' }}
                    disabled={readOnly}
                  />
                </label>
                <label style={{ display: 'flex', flexDirection: 'column', fontSize: '.95rem', color: '#333' }}>
                  Other
                  <input
                    type="text"
                    value={stop.other}
                    onChange={e => {
                      if (readOnly) return;
                      const updated = trip.stops.map(s => s.id === stop.id ? { ...s, other: e.target.value } : s);
                      onUpdateStops(updated);
                      onSaveStop && onSaveStop({ ...stop, other: e.target.value });
                    }}
                    placeholder="damages or things we should know about"
                    style={{ marginTop: '.3rem', padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff' }}
                    disabled={readOnly}
                  />
                </label>
                <label style={{ display: 'flex', alignItems: 'center', fontSize: '.98rem', color: '#007bff', fontWeight: 500 }}>
                  <input
                    type="checkbox"
                    checked={stop.refueling}
                    onChange={e => {
                      if (readOnly) return;
                      const updated = trip.stops.map(s => s.id === stop.id ? { ...s, refueling: e.target.checked } : s);
                      onUpdateStops(updated);
                      onSaveStop && onSaveStop({ ...stop, refueling: e.target.checked });
                    }}
                    style={{ accentColor: '#007bff', width: '1.2rem', height: '1.2rem', marginRight: '.5rem' }}
                    disabled={readOnly}
                  />
                  Refueling
                </label>
                {stop.refueling && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: '1rem', marginTop: '1rem', paddingLeft: '1.5rem' }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '1rem', width: '100%' }}>
                      <span style={{ fontSize: '.95rem', color: '#333', minWidth: 60 }}>Litre</span>
                      <input
                        type="number"
                        value={stop.litre}
                        onChange={e => {
                          if (readOnly) return;
                          const updated = trip.stops.map(s => s.id === stop.id ? { ...s, litre: e.target.value } : s);
                          onUpdateStops(updated);
                          onSaveStop && onSaveStop({ ...stop, litre: e.target.value });
                        }}
                        style={{ padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
                        disabled={readOnly}
                      />
                    </div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '1rem', width: '100%' }}>
                      <span style={{ fontSize: '.95rem', color: '#333', minWidth: 60 }}>Kr/litre</span>
                      <input
                        type="number"
                        value={stop.krlitre}
                        onChange={e => {
                          if (readOnly) return;
                          const updated = trip.stops.map(s => s.id === stop.id ? { ...s, krlitre: e.target.value } : s);
                          onUpdateStops(updated);
                          onSaveStop && onSaveStop({ ...stop, krlitre: e.target.value });
                        }}
                        style={{ padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
                        disabled={readOnly}
                      />
                    </div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '1rem', width: '100%' }}>
                      <span style={{ fontSize: '.95rem', color: '#333', minWidth: 60 }}>Price</span>
                      <input
                        type="number"
                        value={stop.price}
                        onChange={e => {
                          if (readOnly) return;
                          const updated = trip.stops.map(s => s.id === stop.id ? { ...s, price: e.target.value } : s);
                          onUpdateStops(updated);
                          onSaveStop && onSaveStop({ ...stop, price: e.target.value });
                        }}
                        style={{ padding: '.5rem', borderRadius: 4, border: '1px solid #dde', background: '#fff', width: '100%' }}
                        disabled={readOnly}
                      />
                    </div>
                  </div>
                )}
              </div>
              {!readOnly && (
                <div style={{ position: 'absolute', left: 0, bottom: 0 }}>
                  <button
                    className="danger"
                    onClick={() => {
                      const updated = trip.stops.filter(s => s.id !== stop.id);
                      onUpdateStops(updated);
                      onDeleteStop && onDeleteStop(stop.id);
                    }}
                    style={{ borderRadius: 4, fontSize: '.95rem', padding: '.4rem 1.1rem' }}
                  >
                    Delete
                  </button>
                </div>
              )}
            </div>
          )}
        </div>
      ))}
    </div>
  );
};
