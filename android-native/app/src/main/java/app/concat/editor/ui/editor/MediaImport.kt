// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.editor

import java.io.File
import java.io.InputStream

/**
 * Copies a picked stream into app-private media storage.
 *
 * The target is created uniquely so concurrent picks with the same display
 * name cannot truncate one another. A failed copy or close removes only the
 * new target; previously imported media is never touched.
 */
internal fun copyToMediaDirectory(input: InputStream, mediaDir: File, displayName: String): File {
    val safeName = displayName
        .replace(Regex("[^A-Za-z0-9._-]"), "_")
        .takeLast(80)
        .ifBlank { "file" }
    var target: File? = null
    try {
        input.use { source ->
            target = File.createTempFile("picked-", "-$safeName", mediaDir)
            target!!.outputStream().use { destination ->
                source.copyTo(destination, 1 shl 20)
            }
        }
        return checkNotNull(target)
    } catch (error: Throwable) {
        target?.delete()
        throw error
    }
}
