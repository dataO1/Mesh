/// This algorithm computes a euclidean cross-similarity matrix of two sequences of
/// frame features. Similarity values can be optionally binarized
///
/// The default parameters for binarizing are optimized according to [1] for cover
/// song identification using chroma features.
///
/// The input feature arrays are vectors of frames of features in the shape
/// (n_frames, n_features), where 'n_frames' is the number frames, 'n_features' is
/// the number of frame features.
///
/// An exception is also thrown if either one of the input feature arrays are empty
/// or if the output similarity matrix is empty.
///
/// References:
///
/// [1] Serra, J., Serra, X., & Andrzejak, R. G. (2009). Cross recurrence
/// quantification for cover song identification. New Journal of Physics.
///
#[allow(dead_code)]
pub struct CrossSimilarityMatrix<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CrossSimilarityMatrix<'a, crate::Initialized> {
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
    /// Sets the `binarize` parameter.
    ///
    /// whether to binarize the euclidean cross-similarity matrix
    pub fn binarize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binarize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CrossSimilarityMatrix<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CrossSimilarityMatrix {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CrossSimilarityMatrix<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `query_feature`: input frame features of the query song (e.g., a chromagram)
    /// * `reference_feature`: input frame features of the reference song (e.g., a
    /// chromagram)
    pub fn compute(
        &mut self,
        query_feature: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        reference_feature: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<CrossSimilarityMatrixResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("query_feature", query_feature)?;
        self.algorithm.set_input("reference_feature", reference_feature)?;
        Ok(CrossSimilarityMatrixResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for CrossSimilarityMatrix<'a, crate::Initialized> {
    type Output = CrossSimilarityMatrix<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CrossSimilarityMatrix")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CrossSimilarityMatrixResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CrossSimilarityMatrixResult<'algorithm, 'result> {
    /// Get the `csm` output from the computation result.
    ///
    /// # Description
    ///
    /// 2D cross-similarity matrix of two input frame sequences (query vs reference)
    pub fn csm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("csm")?)
    }
}
