import React, { useEffect, useState, useCallback } from 'react';
import { TripEditor } from './TripEditor';

export interface Stop {
  id: number;
  location: string;
  odometer: string;
  errand: string;
  other: string;
  refueling: boolean;
  litre: string;
  krlitre: string;
  price: string;
  open: boolean;
}

export interface Trip {
  id: number;
  name: string;
  vehicle?: string;
  purpose?: string;
  driver?: string;
  stops: Stop[];
  submitted?: boolean;
}

export const App: React.FC = () => {
  const [trips, setTrips] = useState<Trip[]>([{ id: Date.now(), name: new Date().toISOString().slice(0,10), stops: [], submitted: false }]);
  const [selectedTripId, setSelectedTripId] = useState<number | null>(null);
  const [activeTab, setActiveTab] = useState<'active' | 'past'>('active');

  const selectedTrip: Trip | null = trips.find((t: Trip) => t.id === selectedTripId) || null;

  const createTrip = useCallback(() => {
    (async () => {
      const name = new Date().toISOString().slice(0,10);
      const res = await fetch('/api/trips', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name })
      });
      const data = await res.json();
      const id = data.id as number;
      const trip: Trip = { id, name, stops: [], submitted: false };
      setTrips((prev: Trip[]) => [...prev, trip]);
      setSelectedTripId(id);
    })();
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const res = await fetch('/api/trips');
        const data = await res.json();
        // map server shape to Trip
        const mapped: Trip[] = data.map((t: any) => ({ id: t.id, name: t.name, vehicle: t.vehicle, purpose: t.purpose, driver: t.driver, stops: [], submitted: !!t.submitted }));
        setTrips(mapped);
      } catch (e) {
        console.error('Could not load trips', e);
      }
    })();
  }, []);

  const updateTrip = useCallback((id: number, updater: (t: Trip) => Trip) => {
    setTrips((prev: Trip[]) => prev.map((t: Trip) => t.id === id ? updater(t) : t));
  }, []);

  const addStop = useCallback(() => {
    if (!selectedTrip) return;
    updateTrip(selectedTrip.id, (t: Trip) => ({
      ...t,
      stops: [...t.stops, { id: Date.now(), location: '', odometer: '', errand: '', other: '', refueling: false, litre: '', krlitre: '', price: '', open: true }]
    }));
  }, [selectedTrip, updateTrip]);

  const updateStops = useCallback((stops: Stop[]) => {
    if (!selectedTrip) return;
    updateTrip(selectedTrip.id, (t: Trip) => ({ ...t, stops }));
  }, [selectedTrip, updateTrip]);

  return (
    <div className="container">
      {!selectedTrip && (
        <div>
          <div style={{ display: 'flex', gap: '.5rem', marginBottom: '1rem' }}>
            <button className={activeTab === 'active' ? 'primary' : 'secondary'} onClick={() => setActiveTab('active')}>Active Trips</button>
            <button className={activeTab === 'past' ? 'primary' : 'secondary'} onClick={() => setActiveTab('past')}>Past Trips</button>
          </div>

          {activeTab === 'active' && (
            <>
              <button className="primary full" onClick={createTrip}>Create New Trip</button>
              <h2 style={{ marginTop: '1rem' }}>Active Trips</h2>
              {trips
                .slice()
                .filter((t: Trip) => !t.submitted)
                .sort((a: Trip, b: Trip) => b.id - a.id)
                .map((trip: Trip) => (
                  <div key={trip.id} className="trip-button" onClick={() => setSelectedTripId(trip.id)}>{trip.name}</div>
                ))}
            </>
          )}

          {activeTab === 'past' && (
            <>
              <h2 style={{ marginTop: '1rem' }}>Past Trips</h2>
              {trips
                .slice()
                .filter((t: Trip) => !!t.submitted)
                .sort((a: Trip, b: Trip) => b.id - a.id)
                .map((trip: Trip) => (
                  <div key={trip.id} className="trip-button" onClick={() => setSelectedTripId(trip.id)} style={{ opacity: 0.8, cursor: 'pointer' }}>{trip.name}</div>
                ))}
            </>
          )}
        </div>
      )}
      {selectedTrip && (
        <TripEditor
          trip={selectedTrip}
          onBack={() => setSelectedTripId(null)}
          onChange={(trip: Trip) => updateTrip(trip.id, () => trip)}
          onAddStop={addStop}
          onUpdateStops={updateStops}
        />
      )}
    </div>
  );
};
