// German UI texts (UX-06). Every visible text goes through t(); only German ships.
export const de = {
    shell: {
        navigation: 'Hauptnavigation',
        menu: 'Menü',
        closeMenu: 'Menü schließen',
        search: 'Suche',
        searchPlaceholder: 'Suchen …',
        home: 'Start',
        assigned: 'Mir zugewiesen',
        darkMode: 'Dunkles Design',
        signedInAs: 'Angemeldet als {name}',
        logout: 'Abmelden',
        zoneV3: 'V3 – geschützter Bereich',
    },
    chat: {
        title: 'Chat',
        collapse: 'Chat einklappen',
        expand: 'Chat ausklappen',
        empty: 'Noch keine Nachrichten.',
    },
    home: {
        title: 'Start',
        welcome: 'Willkommen',
        intro: 'In der Navigation finden Sie die Suche und alles, was Ihnen zugewiesen ist. Rechts ist der Chat.',
    },
    assigned: {
        title: 'Mir zugewiesen',
        empty: 'Ihnen ist gerade nichts zugewiesen.',
    },
    login: {
        title: 'Anmelden',
        oidc: 'Mit dem Organisationskonto anmelden',
        or: 'oder mit einem lokalen Konto',
        email: 'E-Mail-Adresse',
        password: 'Passwort',
        submit: 'Anmelden',
        none: 'Die Anmeldung ist nicht eingerichtet. Bitte wenden Sie sich an die Administration.',
    },
    search: {
        title: 'Suche',
        prompt: 'Geben Sie links einen Suchbegriff ein.',
        noHits: 'Keine Treffer für „{query}“.',
    },
} as const;
