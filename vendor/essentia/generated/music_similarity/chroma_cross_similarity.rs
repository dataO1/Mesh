/// This algorithm computes a binary cross similarity matrix from two chromagam
/// feature vectors of a query and reference song.
///
/// With default parameters, this algorithm computes cross-similarity of two given
/// input chromagrams as described in [2].
///
/// Use HPCP algorithm for computing the chromagram with default parameters of this
/// algorithm for the best results.
///
/// If parameter 'oti=True', the algorithm transpose the reference song chromagram
/// by optimal transposition index as described in [1].
///
/// If parameter 'otiBinary=True', the algorithm computes the binary cross-
/// similarity matrix based on optimal transposition index between each feature
/// pairs instead of euclidean distance as described in [3].
///
/// The input chromagram should be in the shape (n_frames, numbins), where
/// 'n_frames' is number of frames and 'numbins' for the number of bins in the
/// chromagram. An exception is thrown otherwise.
///
/// An exception is also thrown if either one of the input chromagrams are empty.
///
/// While param 'streaming=True', the algorithm accumulates the input 'queryFeature'
/// in the pairwise similarity matrix calculation on each call of compute() method.
/// You can reset it using the reset() method.
///
/// References:
///
/// [1] Serra, J., Gómez, E., & Herrera, P. (2008). Transposing chroma
/// representations to a common key, IEEE Conference on The Use of Symbols to
/// Represent Music and Multimedia Objects.
///
/// [2] Serra, J., Serra, X., & Andrzejak, R. G. (2009). Cross recurrence
/// quantification for cover song identification.New Journal of Physics.
///
/// [3] Serra, Joan, et al. Chroma binary similarity and local alignment applied
/// to cover song identification. IEEE Transactions on Audio, Speech, and Language
/// Processing 16.6 (2008).
#[allow(dead_code)]
pub struct ChromaCrossSimilarity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ChromaCrossSimilarity<'a, crate::Initialized> {
    /// Sets the `frameStackStride` parameter.
    ///
    /// stride size to form a stack of frames (e.g., 'frameStackStride'=1 to use
    /// consecutive frames; 'frameStackStride'=2 for using every second frame)
    pub fn frame_stack_stride(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameStackStride", value)?;
        Ok(self)
    }
    /// Sets the `otiBinary` parameter.
    ///
    /// whether to use the OTI-based chroma binary similarity method [3]
    pub fn oti_binary(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("otiBinary", value)?;
        Ok(self)
    }
    /// Sets the `binarizePercentile` parameter.
    ///
    /// maximum percent of distance values to consider as similar in each row and each
    /// column
    pub fn binarize_percentile(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binarizePercentile", value)?;
        Ok(self)
    }
    /// Sets the `frameStackSize` parameter.
    ///
    /// number of input frames to stack together and treat as a feature vector for
    /// similarity computation. Choose 'frameStackSize=1' to use the original input
    /// frames without stacking
    pub fn frame_stack_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameStackSize", value)?;
        Ok(self)
    }
    /// Sets the `noti` parameter.
    ///
    /// number of circular shifts to be checked for Optimal Transposition Index [1]
    pub fn noti(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("noti", value)?;
        Ok(self)
    }
    /// Sets the `oti` parameter.
    ///
    /// whether to transpose the key of the reference song to the query song by Optimal
    /// Transposition Index [1]
    pub fn oti(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("oti", value)?;
        Ok(self)
    }
    /// Sets the `streaming` parameter.
    ///
    /// whether to accumulate the input 'queryFeature' in the euclidean similarity
    /// matrix calculation on each compute() method call
    pub fn streaming(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("streaming", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ChromaCrossSimilarity<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ChromaCrossSimilarity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ChromaCrossSimilarity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `query_feature`: frame-wise chromagram of the query song (e.g., a HPCP)
    /// * `reference_feature`: frame-wise chromagram of the reference song (e.g.,
    /// a HPCP)
    pub fn compute(
        &mut self,
        query_feature: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        reference_feature: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<ChromaCrossSimilarityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("query_feature", query_feature)?;
        self.algorithm.set_input("reference_feature", reference_feature)?;
        Ok(ChromaCrossSimilarityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ChromaCrossSimilarity<'a, crate::Initialized> {
    type Output = ChromaCrossSimilarity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ChromaCrossSimilarity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChromaCrossSimilarityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChromaCrossSimilarityResult<'algorithm, 'result> {
    /// Get the `csm` output from the computation result.
    ///
    /// # Description
    ///
    /// 2D binary cross-similarity matrix of the query and reference features
    pub fn csm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("csm")?)
    }
}
