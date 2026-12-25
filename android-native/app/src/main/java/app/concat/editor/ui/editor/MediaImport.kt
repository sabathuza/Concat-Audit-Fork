// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.editor

import java.io.File
import java.io.IOException
import java.io.InputStream
import app.concat.editor.api.ApiException

/** Maximum size of one picked source file copied into private app storage (1 GiB). */
internal const val MAX_PICKED_FILE_BYTES: Long = 1L shl 30
internal const val MAX_PICKED_BATCH_FILES: Int = 50
internal const val MAX_PICKED_BATCH_BYTES: Long = 4L shl 30

/**
 * Copies a picked stream into app-private media storage.
 *
 * The target is created uniquely so concurrent picks with the same display
 * name cannot truncate one another. A failed copy, close, or cancellation
 * check removes only the new target; previously imported media is untouched.
 * The byte ceiling is enforced while streaming, without trusting provider
 * metadata such as OpenableColumns.SIZE.
 */
internal fun copyToMediaDirectory(
    input: InputStream,
    mediaDir: File,
    displayName: String,
    ensureActive: () -> Unit = {},
    maxBytes: Long = MAX_PICKED_FILE_BYTES,
): File {
    require(maxBytes >= 0) { "maxBytes must not be negative" }
    val safeName = displayName
        .replace(Regex("[^A-Za-z0-9._-]"), "_")
        .takeLast(80)
        .ifBlank { "file" }
    var target: File? = null
    try {
        input.use { source ->
            target = File.createTempFile("picked-", "-$safeName", mediaDir)
            target!!.outputStream().use { destination ->
                val buffer = ByteArray(1 shl 20)
                var copiedBytes = 0L
                while (true) {
                    ensureActive()
                    val count = source.read(buffer)
                    if (count < 0) break
                    if (count > 0) {
                        if (count.toLong() > maxBytes - copiedBytes) {
                            throw IOException("Picked file exceeds the " + maxBytes + "-byte import limit")
                        }
                        destination.write(buffer, 0, count)
                        copiedBytes += count.toLong()
                    }
                }
                ensureActive()
            }
        }
        return checkNotNull(target)
    } catch (error: Throwable) {
        target?.let { failed ->
            if (!failed.delete() && failed.exists()) {
                error.addSuppressed(IOException("Could not remove partial media import: ${failed.absolutePath}"))
            }
        }
        throw error
    }
}

/**
 * Keeps a copied file after successful adoption. A non-cancellation failure
 * means the caller received a definitive rejection, so the unadopted copy is
 * removed. Cancellation is different: a synchronous native request may have
 * committed before withContext discards its result on dispatcher handoff.
 * In that ambiguous case preserve the file rather than leave a project
 * referencing a file that cleanup just deleted. This can leave an orphan
 * copy when cancellation happened before the native commit; that is safer
 * than deleting a file whose adoption may already have committed.
 */
internal suspend fun <T> withFileCleanupOnFailure(
    file: File,
    action: suspend (File) -> T,
): T = withFilesCleanupOnFailure(listOf(file)) { action(file) }

/**
 * Cleans copied files only after an explicit API rejection. Cancellation,
 * transport failures, and response-decoding failures are ambiguous because
 * the native transaction may already have committed before the caller lost
 * its result; preserve the source files in those cases.
 */
internal suspend fun <T> withFilesCleanupOnFailure(
    files: List<File>,
    action: suspend (List<File>) -> T,
): T {
    return try {
        action(files)
    } catch (error: Throwable) {
        if (error is ApiException) {
            files.forEach { file ->
                if (!file.delete() && file.exists()) {
                    error.addSuppressed(IOException("Could not remove unadopted media import: ${file.absolutePath}"))
                }
            }
        }
        throw error
    }
}
