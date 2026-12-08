import { Fragment, useEffect, useMemo, useState } from 'react';

import Badge from './Badge';
import { badgeStore } from './badges';
import { findIds, segments } from './ids';

/**
 * A text in which every ID the reader may see renders as a badge (UX-05).
 * IDs the server leaves out (unknown or hidden) stay plain text.
 */
export default function RefText({ text }: { text: string }) {
    const parts = useMemo(() => segments(text), [text]);
    const [, setLoaded] = useState(0);
    useEffect(() => {
        let active = true;
        void badgeStore.load(findIds(text)).then(() => {
            if (active) setLoaded((count) => count + 1);
        });
        return () => {
            active = false;
        };
    }, [text]);
    return (
        <>
            {parts.map((part, index) => {
                const badge = part.id === undefined ? undefined : badgeStore.get(part.id);
                return badge ? <Badge key={index} badge={badge} /> : <Fragment key={index}>{part.text}</Fragment>;
            })}
        </>
    );
}
