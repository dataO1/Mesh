/// This algorithm loads the metadata tags from an audio file as well as outputs its
/// audio properties. Supported audio file types are:
///   - mp3
///   - flac
///   - ogg
/// An exception is thrown if unsupported filetype is given or if the file does
/// not exist.
/// Please observe that the .wav format is not supported. Also note that this
/// algorithm incorrectly calculates the number of channels for a file in mp3 format
/// only for versions less than 1.5 of taglib in Linux and less or equal to 1.5 in
/// Mac OS X
/// If using this algorithm on Windows, you must ensure that the filename is encoded
/// as UTF-8.
/// This algorithm also contains some heuristic to try to deal with encoding errors
/// in the tags and tries to do the appropriate conversion if a problem was found
/// (mostly twice latin1->utf8 conversion).
///
/// MetadataReader reads all metadata tags found in audio and stores them in the
/// pool tagPool. Standard metadata tags found in audio files include strings
/// mentioned in [1,2]. Tag strings are case-sensitive and they are converted to
/// lower-case when stored to the pool. It is possible to filter these tags by using
/// 'filterMetadataTags' parameter. This parameter should specify a white-list of
/// tag strings as they are found in the audio file (e.g., "ARTIST").
///
/// References:
///   [1] https://taglib.github.io/api/classTagLib_1_1PropertyMap.html#details
///
///   [2] https://picard.musicbrainz.org/docs/mappings/
#[allow(dead_code)]
pub struct MetadataReader<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MetadataReader<'a, crate::Initialized> {
    /// Sets the `filterMetadata` parameter.
    ///
    /// if true, only add tags from filterMetadataTags to the pool
    pub fn filter_metadata(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filterMetadata", value)?;
        Ok(self)
    }
    /// Sets the `filename` parameter.
    ///
    /// the name of the file from which to read the tags
    pub fn filename(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filename", value)?;
        Ok(self)
    }
    /// Sets the `filterMetadataTags` parameter.
    ///
    /// the list of tags to whitelist (original taglib names)
    pub fn filter_metadata_tags(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filterMetadataTags", value)?;
        Ok(self)
    }
    /// Sets the `failOnError` parameter.
    ///
    /// if true, the algorithm throws an exception when encountering an error (e.g.
    /// trying to open an unsupported file format), otherwise the algorithm leaves all
    /// fields blank
    pub fn fail_on_error(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("failOnError", value)?;
        Ok(self)
    }
    /// Sets the `tagPoolName` parameter.
    ///
    /// common prefix for tag descriptor names to use in tagPool
    pub fn tag_pool_name(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tagPoolName", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MetadataReader<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MetadataReader {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MetadataReader<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<MetadataReaderResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(MetadataReaderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for MetadataReader<'a, crate::Initialized> {
    type Output = MetadataReader<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MetadataReader")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MetadataReaderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MetadataReaderResult<'algorithm, 'result> {
    /// Get the `artist` output from the computation result.
    ///
    /// # Description
    ///
    /// the artist of the track
    pub fn artist(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("artist")?)
    }
    /// Get the `date` output from the computation result.
    ///
    /// # Description
    ///
    /// the date of publication
    pub fn date(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("date")?)
    }
    /// Get the `title` output from the computation result.
    ///
    /// # Description
    ///
    /// the title of the track
    pub fn title(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("title")?)
    }
    /// Get the `bitrate` output from the computation result.
    ///
    /// # Description
    ///
    /// the bitrate of the track [kb/s]
    pub fn bitrate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bitrate")?)
    }
    /// Get the `channels` output from the computation result.
    ///
    /// # Description
    ///
    /// the number of channels
    pub fn channels(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("channels")?)
    }
    /// Get the `comment` output from the computation result.
    ///
    /// # Description
    ///
    /// the comment field stored in the tags
    pub fn comment(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("comment")?)
    }
    /// Get the `sampleRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the sample rate [Hz]
    pub fn sample_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("sampleRate")?)
    }
    /// Get the `duration` output from the computation result.
    ///
    /// # Description
    ///
    /// the duration of the track, in seconds
    pub fn duration(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("duration")?)
    }
    /// Get the `genre` output from the computation result.
    ///
    /// # Description
    ///
    /// the genre as stored in the tags
    pub fn genre(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("genre")?)
    }
    /// Get the `tracknumber` output from the computation result.
    ///
    /// # Description
    ///
    /// the track number
    pub fn tracknumber(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tracknumber")?)
    }
    /// Get the `album` output from the computation result.
    ///
    /// # Description
    ///
    /// the album on which this track appears
    pub fn album(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("album")?)
    }
    /// Get the `tagPool` output from the computation result.
    ///
    /// # Description
    ///
    /// the pool with all tags that were found
    pub fn tag_pool(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tagPool")?)
    }
}
