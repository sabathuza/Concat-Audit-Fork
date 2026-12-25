// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.editor

import java.io.File
import java.io.IOException
import java.io.InputStream
import app.concat.editor.api.ApiException
import java.nio.file.Files
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MediaImportTest {
    @Test
    fun failedStreamCopyRemovesOnlyItsPartialTarget() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val preexisting = File(directory, "keep.bin").apply { writeText("keep") }
            val broken = object : InputStream() {
                private var sent = false

                override fun read(): Int = throw IOException("single-byte read not expected")

                override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
                    if (sent) throw IOException("injected stream failure")
                    sent = true
                    val bytes = "partial".toByteArray()
                    bytes.copyInto(buffer, offset, 0, minOf(bytes.size, length))
                    return minOf(bytes.size, length)
                }
            }

            try {
                copyToMediaDirectory(broken, directory, "clip.mp4")
                throw AssertionError("copy should fail")
            } catch (expected: IOException) {
                assertEquals("injected stream failure", expected.message)
            }

            assertEquals("keep", preexisting.readText())
            assertEquals(
                listOf(preexisting),
                directory.listFiles().orEmpty().toList(),
            )
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun closeFailureAlsoRemovesTheNewTarget() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val stream = object : InputStream() {
                override fun read(): Int = -1

                override fun read(buffer: ByteArray, offset: Int, length: Int): Int = -1

                override fun close() {
                    throw IOException("injected close failure")
                }
            }

            try {
                copyToMediaDirectory(stream, directory, "clip.mp4")
                throw AssertionError("close should fail")
            } catch (expected: IOException) {
                assertEquals("injected close failure", expected.message)
            }

            assertTrue(
                "a close failure must not leave the newly-created target",
                directory.listFiles().orEmpty().isEmpty(),
            )
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun cancellationDuringCopyRemovesThePartialTarget() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val source = object : InputStream() {
                private var sent = false

                override fun read(): Int = -1

                override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
                    if (sent) return -1
                    sent = true
                    val bytes = "partial".toByteArray()
                    bytes.copyInto(buffer, offset, 0, bytes.size)
                    return bytes.size
                }
            }
            var checks = 0

            try {
                copyToMediaDirectory(source, directory, "clip.mp4") {
                    checks += 1
                    if (checks == 2) throw kotlinx.coroutines.CancellationException("cancelled")
                }
                throw AssertionError("copy should be cancelled")
            } catch (expected: kotlinx.coroutines.CancellationException) {
                assertEquals("cancelled", expected.message)
            }

            assertTrue(
                "cancellation must remove the new partial target",
                directory.listFiles().orEmpty().isEmpty(),
            )
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun failedAdoptionRemovesTheCopiedFile() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val file = copyToMediaDirectory("content".byteInputStream(), directory, "clip.mp4")
            try {
                withFileCleanupOnFailure(file) {
                    throw ApiException("refused", "injected adoption failure")
                }
                throw AssertionError("adoption should fail")
            } catch (expected: ApiException) {
                assertEquals("injected adoption failure", expected.message)
            }
            assertTrue(directory.listFiles().orEmpty().isEmpty())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun successfulAdoptionKeepsTheCopiedFile() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val file = copyToMediaDirectory("content".byteInputStream(), directory, "clip.mp4")
            val result = withFileCleanupOnFailure(file) { adopted ->
                assertEquals("content", adopted.readText())
                "adopted"
            }
            assertEquals("adopted", result)
            assertTrue(file.exists())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun cancelledAdoptionPreservesTheFileBecauseCommitMayHaveSucceeded() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val file = copyToMediaDirectory("content".byteInputStream(), directory, "clip.mp4")
            try {
                withFileCleanupOnFailure(file) {
                    throw kotlinx.coroutines.CancellationException("cancelled")
                }
                throw AssertionError("adoption should be cancelled")
            } catch (expected: kotlinx.coroutines.CancellationException) {
                assertEquals("cancelled", expected.message)
            }
            assertTrue("a cancelled native adoption may already have committed; preserve its source file", file.exists())
            assertEquals("content", file.readText())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun rejectedBatchRemovesEveryNewCopiedFile() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val files = listOf(
                copyToMediaDirectory("one".byteInputStream(), directory, "one.mp4"),
                copyToMediaDirectory("two".byteInputStream(), directory, "two.mp4"),
            )
            try {
                withFilesCleanupOnFailure(files) {
                    throw ApiException("refused", "injected batch rejection")
                }
                throw AssertionError("batch should fail")
            } catch (expected: ApiException) {
                assertEquals("injected batch rejection", expected.message)
            }
            assertTrue(files.none { it.exists() })
            assertTrue(directory.listFiles().orEmpty().isEmpty())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun ambiguousTransportFailurePreservesBatchFiles() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val files = listOf(
                copyToMediaDirectory("one".byteInputStream(), directory, "one.mp4"),
                copyToMediaDirectory("two".byteInputStream(), directory, "two.mp4"),
            )
            try {
                withFilesCleanupOnFailure(files) {
                    throw IOException("response lost after native call")
                }
                throw AssertionError("the transport should fail")
            } catch (expected: IOException) {
                assertEquals("response lost after native call", expected.message)
            }
            assertTrue(files.all { it.exists() })
            assertEquals(listOf("one", "two"), files.map { it.readText() })
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun cancelledBatchPreservesEveryFileBecauseCommitMayHaveSucceeded() = runBlocking {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val files = listOf(
                copyToMediaDirectory("one".byteInputStream(), directory, "one.mp4"),
                copyToMediaDirectory("two".byteInputStream(), directory, "two.mp4"),
            )
            try {
                withFilesCleanupOnFailure(files) {
                    throw kotlinx.coroutines.CancellationException("cancelled")
                }
                throw AssertionError("batch should be cancelled")
            } catch (expected: kotlinx.coroutines.CancellationException) {
                assertEquals("cancelled", expected.message)
            }
            assertTrue(files.all { it.exists() })
            assertEquals(listOf("one", "two"), files.map { it.readText() })
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun repeatedDisplayNamesCreateDistinctFiles() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val first = copyToMediaDirectory("one".byteInputStream(), directory, "same.mp4")
            val second = copyToMediaDirectory("two".byteInputStream(), directory, "same.mp4")

            assertNotEquals(first.absolutePath, second.absolutePath)
            assertEquals("one", first.readText())
            assertEquals("two", second.readText())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun exceedingByteLimitRemovesPartialTarget() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            try {
                copyToMediaDirectory("123456".byteInputStream(), directory, "clip.mp4", maxBytes = 5)
                throw AssertionError("copy should exceed the configured byte limit")
            } catch (expected: IOException) {
                assertTrue(expected.message!!.contains("import limit"))
            }
            assertTrue(
                "an oversized import must not leave a partial target",
                directory.listFiles().orEmpty().isEmpty(),
            )
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun fileAtByteLimitIsAccepted() {
        val directory = Files.createTempDirectory("concat-media-import-test").toFile()
        try {
            val file = copyToMediaDirectory("12345".byteInputStream(), directory, "clip.mp4", maxBytes = 5)
            assertEquals("12345", file.readText())
        } finally {
            directory.deleteRecursively()
        }
    }
}
