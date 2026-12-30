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
