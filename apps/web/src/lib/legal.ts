// Privacy policy, terms and account deletion (Play Store requirements). Ported from the
// legacy policy (commit 5965f28) and updated for the rebuilt app.
import type { Lang } from './content'

export type Doc = { title: string; updated: string; sections: { h: string; p: string[] }[] }
const UPDATED = '2026-10-25'

export const privacy: Record<Lang, Doc> = {
  ar: {
    title: 'سياسة الخصوصية',
    updated: UPDATED,
    sections: [
      {
        h: 'مقدمة',
        p: [
          'نلتزم في منتوج بلادي بحماية بياناتكم. تشرح هذه السياسة ما نجمعه ولماذا وكيف يمكنكم التحكم فيه. باستخدام التطبيق توافقون عليها.',
        ],
      },
      {
        h: 'البيانات التي نجمعها',
        p: [
          'الحساب: رقم الهاتف (للتحقق برمز SMS)، الاسم، الولاية والبلدية، والدور (فلاح، وكيل، مشتري). حساب Google اختياري.',
          'الإعلانات والطلبات: المحاصيل، الأراضي، العتاد، الأسعار، الصور، روابط الفيديو، الطلبات المسبقة وطلبات المعاينة والتقييمات.',
          'الموقع: فقط عندما تضغطون «استخدم موقعي» أو تحددون مكان الإعلان على الخريطة، وبإذنكم.',
          'الصور: تُعاد معالجتها على خوادمنا وتُحذف البيانات الوصفية (مثل GPS) من الصور المنشورة.',
          'الإشعارات: معرّف الجهاز لدى Firebase Cloud Messaging (Google) لإرسال الإشعارات.',
          'بيانات تقنية: عنوان IP، نوع الجهاز، إصدار التطبيق وسجلات الأخطاء لأغراض الأمان والصيانة.',
        ],
      },
      {
        h: 'كيف نستخدمها',
        p: [
          'تشغيل السوق: عرض الإعلانات، توصيل الطلبات، وكشف رقم الهاتف للطرف الآخر فقط بعد قبول الطلب.',
          'مراجعة الإعلانات قبل نشرها ومكافحة الاحتيال.',
          'المساعد الذكي: الأسئلة والصور التي ترسلونها للمساعد تُرسل إلى مزود ذكاء اصطناعي خارجي للحصول على الإجابة، ولا تُستعمل لتدريب النماذج حسب شروط المزود.',
          'لا نبيع بياناتكم ولا نعرض إعلانات تجارية.',
        ],
      },
      {
        h: 'المشاركة',
        p: [
          'مع مزودي الخدمة الضروريين فقط: الاستضافة، إرسال الرسائل القصيرة، Firebase للإشعارات، ومزود المساعد الذكي. أو عند طلب قانوني من السلطات الجزائرية.',
        ],
      },
      {
        h: 'الحفظ والحذف',
        p: [
          'يمكنكم حذف حسابكم من «حسابي ← حذف الحساب». تُحذف البيانات نهائيا بعد 30 يوما، ويمكن التراجع بتسجيل الدخول قبل ذلك. تُحفظ بعض السجلات الضرورية قانونيا لمدة محدودة.',
        ],
      },
      {
        h: 'الأمان',
        p: ['الاتصالات مشفرة (HTTPS)، رموز الدخول قصيرة المدة، والنسخ الاحتياطية مشفرة.'],
      },
      {
        h: 'حقوقكم',
        p: [
          'يمكنكم الاطلاع على بياناتكم وتصحيحها وحذفها. للتواصل: عبر رقم الدعم في التطبيق أو الموقع.',
        ],
      },
    ],
  },
  fr: {
    title: 'Politique de confidentialité',
    updated: UPDATED,
    sections: [
      {
        h: 'Introduction',
        p: [
          'Mantoudj Bladi protège vos données. Cette politique explique ce que nous collectons, pourquoi, et comment vous gardez le contrôle. En utilisant l’application, vous l’acceptez.',
        ],
      },
      {
        h: 'Données collectées',
        p: [
          'Compte : numéro de téléphone (vérification par SMS), nom, wilaya et commune, rôle (agriculteur, agent, acheteur). Compte Google facultatif.',
          'Annonces et demandes : récoltes, terres, matériel, prix, photos, liens vidéo, pré-commandes, demandes de visite et avis.',
          'Position : uniquement quand vous appuyez sur « Utiliser ma position » ou placez une annonce sur la carte, avec votre accord.',
          'Photos : retraitées sur nos serveurs ; les métadonnées (dont GPS) sont supprimées des images publiées.',
          'Notifications : l’identifiant Firebase Cloud Messaging (Google) de l’appareil.',
          'Données techniques : adresse IP, type d’appareil, version de l’app et journaux d’erreurs, pour la sécurité et la maintenance.',
        ],
      },
      {
        h: 'Utilisation',
        p: [
          'Faire fonctionner le marché : afficher les annonces, transmettre les demandes, et révéler le numéro à l’autre partie seulement après acceptation.',
          'Vérifier les annonces avant publication et lutter contre la fraude.',
          'Assistant : les questions et photos envoyées sont transmises à un fournisseur d’IA externe pour obtenir la réponse ; elles ne servent pas à entraîner les modèles selon les conditions du fournisseur.',
          'Nous ne vendons pas vos données et n’affichons pas de publicité.',
        ],
      },
      {
        h: 'Partage',
        p: [
          'Uniquement avec les prestataires nécessaires : hébergement, envoi de SMS, Firebase pour les notifications, fournisseur de l’assistant. Ou sur demande légale des autorités algériennes.',
        ],
      },
      {
        h: 'Conservation et suppression',
        p: [
          'Supprimez votre compte depuis « Profil → Supprimer le compte ». Les données sont effacées définitivement après 30 jours ; reconnectez-vous avant pour annuler. Certains journaux légalement requis sont conservés pour une durée limitée.',
        ],
      },
      {
        h: 'Sécurité',
        p: [
          'Communications chiffrées (HTTPS), jetons de connexion de courte durée, sauvegardes chiffrées.',
        ],
      },
      {
        h: 'Vos droits',
        p: [
          'Vous pouvez consulter, corriger et supprimer vos données. Contact : le numéro d’assistance dans l’application ou sur le site.',
        ],
      },
    ],
  },
}

export const terms: Record<Lang, Doc> = {
  ar: {
    title: 'شروط الاستخدام',
    updated: UPDATED,
    sections: [
      {
        h: 'الخدمة',
        p: [
          'منتوج بلادي منصة تربط الفلاحين والوكلاء والمشترين. الاتفاقات والدفع والتوصيل تتم مباشرة بين المستخدمين وخارج التطبيق، ولسنا طرفا فيها.',
        ],
      },
      { h: 'الحساب', p: ['يجب تقديم معلومات صحيحة. أنتم مسؤولون عن نشاط حسابكم.'] },
      {
        h: 'الإعلانات',
        p: [
          'تخضع كل الإعلانات للمراجعة. يُمنع نشر معلومات كاذبة أو منتجات محظورة أو محتوى مسيء. يحق لنا رفض أو حذف أي إعلان وإيقاف الحسابات المخالفة.',
        ],
      },
      {
        h: 'الوكلاء',
        p: [
          'الوكيل يمثل الفلاح بموجب وكالة يمكن للفلاح إنهاؤها في أي وقت. نسبة العمولة المذكورة للعلم فقط.',
        ],
      },
      {
        h: 'المساعد الذكي',
        p: ['إجابات المساعد إرشادية وقد تحتوي أخطاء. استشيروا مختصا قبل القرارات المهمة.'],
      },
      {
        h: 'المسؤولية',
        p: ['لا نضمن جودة المنتجات أو تنفيذ الصفقات. استخدموا التقييمات وتحققوا بأنفسكم.'],
      },
    ],
  },
  fr: {
    title: 'Conditions d’utilisation',
    updated: UPDATED,
    sections: [
      {
        h: 'Le service',
        p: [
          'Mantoudj Bladi met en relation agriculteurs, agents et acheteurs. Accords, paiements et livraisons se font directement entre utilisateurs, hors de l’application ; nous n’y sommes pas partie.',
        ],
      },
      {
        h: 'Compte',
        p: [
          'Vous devez fournir des informations exactes et êtes responsable de l’activité de votre compte.',
        ],
      },
      {
        h: 'Annonces',
        p: [
          'Toutes les annonces sont vérifiées. Informations fausses, produits interdits ou contenus offensants sont interdits. Nous pouvons refuser ou retirer une annonce et suspendre les comptes en infraction.',
        ],
      },
      {
        h: 'Agents',
        p: [
          'Un agent représente un agriculteur au titre d’un mandat que l’agriculteur peut révoquer à tout moment. La commission indiquée est purement informative.',
        ],
      },
      {
        h: 'Assistant',
        p: [
          'Les réponses de l’assistant sont indicatives et peuvent contenir des erreurs. Consultez un spécialiste avant toute décision importante.',
        ],
      },
      {
        h: 'Responsabilité',
        p: [
          'Nous ne garantissons ni la qualité des produits ni l’exécution des transactions. Fiez-vous aux avis et vérifiez par vous-même.',
        ],
      },
    ],
  },
}

export const deletion: Record<Lang, Doc> = {
  ar: {
    title: 'حذف الحساب',
    updated: UPDATED,
    sections: [
      {
        h: 'من داخل التطبيق',
        p: ['افتحوا «حسابي» ثم «حذف الحساب» وأكدوا. يتم تسجيل الخروج من كل الأجهزة فورا.'],
      },
      {
        h: 'ماذا يُحذف؟',
        p: [
          'الحساب، الملف الشخصي، الإعلانات، الصور، الطلبات والإشعارات بعد 30 يوما. التقييمات التي كتبتموها تصبح مجهولة. يمكن التراجع بتسجيل الدخول خلال هذه المدة.',
        ],
      },
      {
        h: 'بدون الوصول للتطبيق',
        p: ['اتصلوا برقم الدعم أو راسلونا عبر واتساب من الرقم المسجل، وسنحذف الحساب خلال 7 أيام.'],
      },
    ],
  },
  fr: {
    title: 'Supprimer le compte',
    updated: UPDATED,
    sections: [
      {
        h: 'Depuis l’application',
        p: [
          'Ouvrez « Profil » puis « Supprimer le compte » et confirmez. Vous êtes déconnecté de tous vos appareils immédiatement.',
        ],
      },
      {
        h: 'Ce qui est supprimé',
        p: [
          'Compte, profil, annonces, photos, demandes et notifications après 30 jours. Les avis que vous avez écrits deviennent anonymes. Reconnectez-vous pendant ce délai pour annuler.',
        ],
      },
      {
        h: 'Sans accès à l’application',
        p: [
          'Appelez l’assistance ou écrivez-nous sur WhatsApp depuis le numéro du compte : nous supprimerons le compte sous 7 jours.',
        ],
      },
    ],
  },
}
