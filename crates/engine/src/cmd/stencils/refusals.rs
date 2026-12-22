            ID,
            format!(
                "the open stencils together would hold more than one drawing file may ({} MiB of XML, {} million items and {} MiB of pictures): close one with stencil.close first",
                MAX_OPEN_XML_BYTES / (1024 * 1024),
                MAX_OPEN_ITEMS / 1_000_000,
                MAX_OPEN_MEDIA_BYTES / (1024 * 1024)
            ),
