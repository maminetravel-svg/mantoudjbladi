// Android App Links: lets https://<site>/l/<id> open the app directly.
// APP_CERT_SHA256 = comma-separated signing certificate fingerprints (release, plus
// the committed debug key for dev builds), set at deploy time.
export const prerender = true

const DEBUG_CERT =
  '8A:0A:F6:89:57:D8:7E:91:B8:42:5A:F0:87:23:69:EE:E7:74:A2:DD:A9:6E:0D:4B:D7:8D:75:CE:F1:2A:80:B0'

export function GET() {
  const certs = (process.env.APP_CERT_SHA256 ?? DEBUG_CERT)
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
  const body = [
    {
      relation: ['delegate_permission/common.handle_all_urls'],
      target: {
        namespace: 'android_app',
        package_name: 'dz.mantoudj.fellahbladi',
        sha256_cert_fingerprints: certs,
      },
    },
  ]
  return new Response(JSON.stringify(body, null, 2), {
    headers: { 'content-type': 'application/json' },
  })
}
