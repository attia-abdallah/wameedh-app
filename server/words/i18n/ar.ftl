# What a note says, Arabic: read in Inbox (P2.14) and sent to a phone or browser (P2.15).
# The app adds these to its own texts.

## Notes
inbox-says = { $name }: { $what }
inbox-title = لقبك الجديد: { $titles }
inbox-title-in = لقبك الجديد في { $workshop }: { $titles }
inbox-powers = لديك صلاحيات جديدة
inbox-powers-in = لديك صلاحيات جديدة في { $workshop }
inbox-powers-body = ما تفتحه موجود في الإدارة.
inbox-stars = { $n ->
    [one] حصلت على نجمة
    [two] حصلت على نجمتين
    [few] حصلت على { $n } نجوم
   *[other] حصلت على { $n } نجمة
}
inbox-stars-body = يراها الجميع في ملفك العام.
badge-came = حضر ورشة
badge-regular = منتظم
badge-certified = حاصل على شهادة
badge-helping = يد العون
inbox-badge = شارة جديدة: { $badge }
badge-why-check_in = { $n ->
    [one] أول حضور لك.
    [two] حضرت مرتين.
    [few] { $n } مرات حضور.
   *[other] { $n } مرة حضور.
}
badge-why-check_in-year = { $n ->
    [one] حضور هذه السنة.
    [two] حضرت مرتين هذه السنة.
    [few] { $n } مرات حضور هذه السنة.
   *[other] { $n } مرة حضور هذه السنة.
}
badge-why-certificate = { $n ->
    [one] أول شهادة لك.
    [two] شهادتان.
    [few] { $n } شهادات.
   *[other] { $n } شهادة.
}
badge-why-certificate-year = { $n ->
    [one] شهادة هذه السنة.
    [two] شهادتان هذه السنة.
    [few] { $n } شهادات هذه السنة.
   *[other] { $n } شهادة هذه السنة.
}
badge-why-helped = { $n ->
    [one] ساعدت في ورشة.
    [two] ساعدت في ورشتين.
    [few] ساعدت في { $n } ورشات.
   *[other] ساعدت في { $n } ورشة.
}
badge-why-helped-year = { $n ->
    [one] ساعدت في ورشة هذه السنة.
    [two] ساعدت في ورشتين هذه السنة.
    [few] ساعدت في { $n } ورشات هذه السنة.
   *[other] ساعدت في { $n } ورشة هذه السنة.
}
badge-why-ticket = { $n ->
    [one] أول تذكرة أنجزتها.
    [two] أنجزت تذكرتين.
    [few] أنجزت { $n } تذاكر.
   *[other] أنجزت { $n } تذكرة.
}
badge-why-ticket-year = { $n ->
    [one] تذكرة أنجزتها هذه السنة.
    [two] أنجزت تذكرتين هذه السنة.
    [few] أنجزت { $n } تذاكر هذه السنة.
   *[other] أنجزت { $n } تذكرة هذه السنة.
}
badge-why-handed_in = { $n ->
    [one] أول مهمة سلّمتها.
    [two] سلّمت مهمتين.
    [few] سلّمت { $n } مهام.
   *[other] سلّمت { $n } مهمة.
}
badge-why-handed_in-year = { $n ->
    [one] مهمة سلّمتها هذه السنة.
    [two] سلّمت مهمتين هذه السنة.
    [few] سلّمت { $n } مهام هذه السنة.
   *[other] سلّمت { $n } مهمة هذه السنة.
}
inbox-ticket = تذكرتك في { $workshop }
inbox-certificate = شهادتك في { $workshop } جاهزة
inbox-certificate-body = افتحها، أو نزّل ملف PDF، أو شارك رابط التحقق منها.
inbox-certificate-again = تم تحديث شهادتك في { $workshop }
inbox-certificate-again-body = نزّلها من جديد للحصول على النسخة الجديدة.
inbox-certificate-withdrawn = سُحبت شهادتك في { $workshop }
inbox-certificate-withdrawn-body = لم تعد صالحة. للأسئلة: wameedh.sc@gmail.com
inbox-handover = تسليم المهام { $year }
inbox-handover-on = تسليم المهام يوم { $day }
inbox-handover-body = تنتقل الألقاب وصلاحياتها إلى أصحابها الجدد في ذلك اليوم.
inbox-handover-cancelled = أُلغي تسليم المهام
inbox-handover-cancelled-body = يحتفظ كل واحد بألقابه الآن.
inbox-handover-done = بدأ مكتب { $year }
inbox-handover-done-body = صارت الألقاب وصلاحياتها عند أصحابها الجدد.
inbox-unknown = ملاحظة لا يستطيع هذا الإصدار عرضها
inbox-unknown-body = حدّث التطبيق لقراءتها.
inbox-reminder = تذكير: { $what }
inbox-seat-freed = أُخلي مقعدك في { $workshop }
inbox-session-gone = أُلغيت: { $what }
inbox-session-was = كانت مبرمجة يوم { $when }
inbox-group-moved = { $workshop }: أنت الآن في { $group }
inbox-group-room = القاعة: { $room }
inbox-group-none = { $workshop }: لم تعد هناك أفواج
inbox-group-none-body = احضر في المواعيد المذكورة في صفحة الورشة.
inbox-task-n = المهمة { $n }. { $title }
inbox-task-new = مهمة جديدة: { $task }
inbox-task-due = آخر أجل: { $when }
inbox-task-reopened = أُعيد فتحها لك: { $task }
inbox-task-until = حتى { $when }
inbox-task-done = أُنجزت: { $task }
inbox-team-job = عمل فريقك: { $title }
inbox-tkt-new = فتح لك { $name } تذكرة
inbox-tkt-reply = رد { $name } على { $title }
inbox-tkt-took = تكفّل { $name } بـ { $title }
inbox-tkt-offer = يعرض { $name } المساعدة في { $title }
inbox-tkt-done = اكتمل: { $title }
inbox-tkt-added = أضافك { $name } إلى { $title }
inbox-tkt-app = وميض
inbox-mee-invited = دعوة من { $name } إلى اجتماع
inbox-mee-moved = تغيّر موعد { $title } أو مكانه
inbox-mee-added = إضافة من { $name } إلى { $title }
inbox-mee-cancelled = أُلغي { $title }

## Titles
title-app-admin = مسؤول التطبيق
title-president = الرئيس
title-vice-president = نائب الرئيس
title-secretary = الأمين العام
title-head-of-projects = مسؤول المشاريع
title-project-head = رئيس مشروع
title-head-of-media = مسؤول الإعلام
title-media-team = فريق الإعلام
title-head-of-logistics = مسؤول اللوجستيك
title-logistics = اللوجستيك
title-external-relations = العلاقات الخارجية
title-sponsoring = الرعاية
title-events = قسم الفعاليات
title-learning = قسم التعلّم
title-board-member = عضو المكتب
title-mentor = مؤطر
title-teacher = أستاذ
title-chairman = رئيس المجلس
title-member = عضو

## Parts of a workshop, and a session's name
wm-missing-basics = الأساسيات ناقصة
wm-missing-artwork = الصورة ناقصة
wm-missing-audience = الجمهور ناقص
wm-missing-sessions = الحصص ناقصة
wm-missing-seats = المقاعد ناقصة
wm-missing-form = استمارة التسجيل ناقصة
wm-missing-content = محتوى الحصص ناقص
wm-missing-instructors = المكوّنون ناقصون
tk-row = { $name }، الحصة { $n }

## The two answers to a reminder
rm-coming = سأحضر
rm-cant = لا أستطيع الحضور

inbox-tagged = { $n ->
    [one] أنت في صورة
    [two] أنت في صورتين
    [few] أنت في { $n } صور
   *[other] أنت في { $n } صورة
}
inbox-tagged-videos = { $n ->
    [one] أنت في فيديو
    [two] أنت في فيديوهين
    [few] أنت في { $n } فيديوهات
   *[other] أنت في { $n } فيديو
}
inbox-tagged-both = أنت في { $n } من الصور والفيديوهات
inbox-recap = سنتك في وميض جاهزة
inbox-recap-body = { $years }، على مسار واحد.

## Projects (P6.06 to P6.08)
inbox-prj-asked = يطلب { $name } الانضمام إلى { $project }
inbox-prj-asked-n = { $n ->
    [one] شخص واحد يطلب الانضمام إلى { $project }
    [two] شخصان يطلبان الانضمام إلى { $project }
    [few] { $n } أشخاص يطلبون الانضمام إلى { $project }
   *[other] { $n } شخصًا يطلبون الانضمام إلى { $project }
}
inbox-prj-accepted = أنت الآن في { $project }
inbox-prj-refused = ليس هذه المرة لمشروع { $project }
inbox-prj-mentor = أنت مؤطّر { $project }
inbox-prj-mentor-body = فريقه ومهامه وطلباته بين يديك.
inbox-prj-gone = حُذف { $project }

## The project space (P6.19)
inbox-prj-task = مهمة جديدة: { $task }
inbox-prj-due = قبل { $when }
inbox-prj-handed = سلّم { $name } { $task }
inbox-prj-validated = اعتُمدت { $task }
inbox-prj-reopened = أُعيد فتح { $task }
inbox-prj-left = غادر { $name } { $project }
inbox-prj-off = لم تعد في فريق { $project }
inbox-prj-added = أنت الآن في { $project }
