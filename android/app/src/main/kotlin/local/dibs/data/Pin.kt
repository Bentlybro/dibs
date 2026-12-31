package local.dibs.data

import android.annotation.SuppressLint
import java.security.MessageDigest
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.concurrent.TimeUnit
import javax.net.ssl.SSLContext
import javax.net.ssl.X509TrustManager
import okhttp3.OkHttpClient

/** Trusts one certificate: the one whose fingerprint was in the scanned code. */
@SuppressLint("CustomX509TrustManager")
class Pin(private val fingerprint: String) : X509TrustManager {
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {
        val found = MessageDigest.getInstance("SHA-256").digest(chain[0].encoded).joinToString("") { "%02x".format(it) }
        if (found != fingerprint) throw CertificateException("This is not the PC you paired with.")
    }

    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) = throw CertificateException()

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

fun clientFor(cert: String): OkHttpClient {
    val pin = Pin(cert)
    val tls = SSLContext.getInstance("TLS").apply { init(null, arrayOf(pin), null) }
    return OkHttpClient.Builder()
        .sslSocketFactory(tls.socketFactory, pin)
        // The certificate is checked above; the PC's address may change.
        .hostnameVerifier { _, _ -> true }
        .connectTimeout(4, TimeUnit.SECONDS)
        .readTimeout(70, TimeUnit.SECONDS)
        .build()
}
