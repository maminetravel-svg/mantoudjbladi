// Website copy, one object per locale. Keys must match across `ar` and `fr` (enforced by the type).
export type Lang = 'ar' | 'fr'
export const LANGS: Lang[] = ['ar', 'fr']
export const SITE = 'https://mantoudjbladi.dz'

const ar = {
  name: 'منتوج بلادي',
  tagline: 'السوق الفلاحي الذي يربط الفلاح بالمشتري',
  heroTitle: 'من الحقل إلى المشتري، مباشرة',
  heroText: 'اعرض محاصيلك، اعثر على وكيل في ولايتك، أو اطلب مسبقا من أفضل الفلاحين في الجزائر.',
  download: 'حمّل لأندرويد',
  iosSoon: 'iOS قريبا',
  safe: 'تطبيق موقع ومراجع، بدون إعلانات',
  version: 'الإصدار {v} · {size}',
  forWho: 'لمن هذا التطبيق؟',
  roles: [
    {
      t: 'الفلاح',
      d: 'اعرض محاصيلك مع الصور ومرحلة النمو، واستقبل الطلبات المسبقة وطلبات المعاينة.',
    },
    { t: 'الوكيل', d: 'مثّل فلاحي منطقتك، سجّلهم وانشر محاصيلهم حتى بدون إنترنت.' },
    { t: 'المشتري', d: 'ابحث حسب الولاية والمحصول، اطلب مسبقا أو اطلب زيارة الحقل.' },
  ],
  howTitle: 'كيف يعمل؟',
  how: [
    'سجّل برقم هاتفك في دقيقة',
    'انشر أو ابحث عن محصول، أرض أو عتاد',
    'بعد قبول الطلب تتواصلان مباشرة بالهاتف أو واتساب',
  ],
  featuresTitle: 'كل ما تحتاجه',
  features: [
    ['خريطة الجزائر', 'شاهد الإعلانات القريبة منك على الخريطة'],
    ['يعمل بدون إنترنت', 'الوكلاء يسجّلون في الحقل والتطبيق يرسل لاحقا'],
    ['مساعد فلاحي ذكي', 'أسئلة عن الأمراض، السقي والمواسم'],
    ['إشعارات فورية', 'تعرف فور وصول طلب جديد'],
    ['أراضي وعتاد', 'بيع، كراء وشراكة'],
    ['بالعربية والفرنسية', 'واجهة سهلة لكل الأعمار'],
  ],
  mapTitle: 'إعلانات في كل الولايات',
  statsListings: 'إعلان منشور',
  statsFarmers: 'فلاح',
  statsAgents: 'وكيل',
  videosTitle: 'من قناتنا',
  faqTitle: 'أسئلة شائعة',
  faq: [
    ['هل التطبيق مجاني؟', 'نعم، التسجيل والنشر مجانيان.'],
    ['هل يتم الدفع داخل التطبيق؟', 'لا. الاتفاق والدفع والتوصيل تتم مباشرة بينكم.'],
    [
      'كيف أثبت ملف APK؟',
      'حمّل الملف، افتحه، واسمح لمتصفحك بتثبيت التطبيقات عند الطلب. التفاصيل في صفحة التحميل.',
    ],
    ['هل التطبيق متوفر على iOS؟', 'قريبا. نسخة أندرويد متوفرة الآن.'],
  ],
  support: 'الدعم',
  call: 'اتصل بنا',
  whatsapp: 'واتساب',
  privacy: 'سياسة الخصوصية',
  terms: 'شروط الاستخدام',
  deleteAccount: 'حذف الحساب',
  rights: '© {y} منتوج بلادي',
  dlTitle: 'تحميل التطبيق',
  dlText: 'النسخة الرسمية الموقعة لهواتف أندرويد 7 فما فوق.',
  dlButton: 'تحميل APK',
  dlChecksum: 'بصمة SHA-256 للتحقق',
  dlSteps: 'خطوات التثبيت',
  dlStepList: [
    'اضغط على «تحميل APK» وانتظر انتهاء التحميل.',
    'افتح الملف من الإشعارات أو من مجلد التنزيلات.',
    'إذا ظهرت رسالة «تثبيت تطبيقات غير معروفة»، اضغط «الإعدادات» وفعّل «السماح من هذا المصدر».',
    'ارجع واضغط «تثبيت». التحديثات القادمة تتم من داخل التطبيق.',
  ],
  dlQr: 'على الحاسوب؟ امسح الرمز بهاتفك',
  dlNone: 'سيتوفر التحميل قريبا.',
  openInApp: 'افتح في التطبيق',
  shareTitle: 'إعلان على منتوج بلادي',
  shareLoading: 'جاري التحميل…',
  shareMissing: 'هذا الإعلان غير متوفر.',
  updated: 'آخر تحديث: {d}',
}

const fr: typeof ar = {
  name: 'Mantoudj Bladi',
  tagline: 'Le marché agricole qui relie agriculteurs et acheteurs',
  heroTitle: 'Du champ à l’acheteur, directement',
  heroText:
    'Publiez vos récoltes, trouvez un agent dans votre wilaya ou pré-commandez auprès des meilleurs agriculteurs d’Algérie.',
  download: 'Télécharger pour Android',
  iosSoon: 'iOS bientôt',
  safe: 'Application signée et vérifiée, sans publicité',
  version: 'Version {v} · {size}',
  forWho: 'Pour qui ?',
  roles: [
    {
      t: 'Agriculteur',
      d: 'Publiez vos récoltes avec photos et stade de culture, recevez pré-commandes et demandes de visite.',
    },
    {
      t: 'Agent',
      d: 'Représentez les agriculteurs de votre région, enregistrez-les et publiez leurs récoltes même hors ligne.',
    },
    {
      t: 'Acheteur',
      d: 'Cherchez par wilaya et culture, pré-commandez ou demandez une visite du champ.',
    },
  ],
  howTitle: 'Comment ça marche ?',
  how: [
    'Inscrivez-vous avec votre numéro en une minute',
    'Publiez ou cherchez une récolte, une terre ou du matériel',
    'Une fois la demande acceptée, contactez-vous par téléphone ou WhatsApp',
  ],
  featuresTitle: 'Tout ce qu’il faut',
  features: [
    ['Carte de l’Algérie', 'Les annonces proches de vous sur la carte'],
    ['Fonctionne hors ligne', 'Les agents saisissent au champ, l’envoi se fait plus tard'],
    ['Assistant agricole', 'Maladies, irrigation, calendrier des cultures'],
    ['Notifications instantanées', 'Soyez prévenu de chaque nouvelle demande'],
    ['Terres et matériel', 'Vente, location et partenariat'],
    ['Arabe et français', 'Une interface simple pour tous'],
  ],
  mapTitle: 'Des annonces dans toutes les wilayas',
  statsListings: 'annonces publiées',
  statsFarmers: 'agriculteurs',
  statsAgents: 'agents',
  videosTitle: 'Sur notre chaîne',
  faqTitle: 'Questions fréquentes',
  faq: [
    ['L’application est-elle gratuite ?', 'Oui, l’inscription et la publication sont gratuites.'],
    [
      'Le paiement se fait-il dans l’application ?',
      'Non. Accord, paiement et livraison se font directement entre vous.',
    ],
    [
      'Comment installer le fichier APK ?',
      'Téléchargez-le, ouvrez-le et autorisez votre navigateur à installer des applications si demandé. Détails sur la page de téléchargement.',
    ],
    ['Est-ce disponible sur iOS ?', 'Bientôt. La version Android est disponible dès maintenant.'],
  ],
  support: 'Assistance',
  call: 'Nous appeler',
  whatsapp: 'WhatsApp',
  privacy: 'Politique de confidentialité',
  terms: 'Conditions d’utilisation',
  deleteAccount: 'Supprimer le compte',
  rights: '© {y} Mantoudj Bladi',
  dlTitle: 'Télécharger l’application',
  dlText: 'La version officielle signée, pour Android 7 et plus.',
  dlButton: 'Télécharger l’APK',
  dlChecksum: 'Empreinte SHA-256 pour vérification',
  dlSteps: 'Étapes d’installation',
  dlStepList: [
    'Appuyez sur « Télécharger l’APK » et attendez la fin du téléchargement.',
    'Ouvrez le fichier depuis les notifications ou le dossier Téléchargements.',
    'Si « Installer des applications inconnues » s’affiche, ouvrez « Paramètres » et activez « Autoriser cette source ».',
    'Revenez et appuyez sur « Installer ». Les mises à jour suivantes se font dans l’application.',
  ],
  dlQr: 'Sur ordinateur ? Scannez avec votre téléphone',
  dlNone: 'Le téléchargement sera bientôt disponible.',
  openInApp: 'Ouvrir dans l’application',
  shareTitle: 'Annonce sur Mantoudj Bladi',
  shareLoading: 'Chargement…',
  shareMissing: 'Cette annonce n’est pas disponible.',
  updated: 'Dernière mise à jour : {d}',
}

export const content = { ar, fr }
export type Content = typeof ar
export const fill = (s: string, v: Record<string, string | number>) =>
  s.replace(/\{(\w+)\}/g, (_, k) => String(v[k] ?? ''))
