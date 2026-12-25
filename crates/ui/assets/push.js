// P2.15 on the web: shows a notification when the app isn't open, and opens the app at its
// note. The text comes ready from the server, in this device's language (server/src/push.rs).
// Nothing is cached here: the app itself always comes from the network.

self.addEventListener("push", (event) => {
  let n;
  try {
    n = event.data.json();
  } catch {
    return;
  }
  // A reminder is answered from its buttons (P2.11).
  const actions = n.yes && n.no
    ? [{ action: "yes", title: n.yes }, { action: "no", title: n.no }]
    : [];
  // The bell of a page that is open.
  const tell = self.clients.matchAll({ type: "window", includeUncontrolled: true })
    .then((pages) => pages.forEach((page) => page.postMessage({ came: true })));
  event.waitUntil(Promise.all([tell, self.registration.showNotification(n.title, {
    body: n.body,
    lang: n.lang,
    dir: n.lang === "ar" ? "rtl" : "ltr",
    // The same note sent twice shows once.
    tag: n.note,
    icon: "/apple-touch-icon-180.png",
    data: { note: n.note, session: n.session },
    actions,
  })]));
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  const { note, session } = event.notification.data ?? {};
  const answer = event.action === "yes" || event.action === "no" ? event.action : null;
  event.waitUntil((async () => {
    const open = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
    for (const page of open) {
      try {
        await page.focus();
        page.postMessage({ note, session, answer });
        return;
      } catch {
        // Closed meanwhile: the next one, or a new window.
      }
    }
    await self.clients.openWindow(`/inbox/${encodeURIComponent(note)}${answer ? `?answer=${answer}&session=${encodeURIComponent(session)}` : ""}`);
  })());
});
