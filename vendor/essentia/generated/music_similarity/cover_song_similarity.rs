/// This algorithm computes a cover song similiarity measure from a binary cross
/// similarity matrix input between two chroma vectors of a query and reference song
/// using various alignment constraints of smith-waterman local-alignment algorithm.
///
/// This algorithm expects to recieve the binary similarity matrix input from
/// essentia 'ChromaCrossSimilarity' algorithm or essentia 'CrossSimilarityMatrix'
/// with parameter 'binarize=True'.
///
/// The algorithm provides two different allignment contraints for computing the
/// smith-waterman score matrix (check references).
///
/// Exceptions are thrown if the input similarity matrix is not binary or empty.
///
/// References:
///
/// [1] Smith-Waterman algorithm (Wikipedia, https://en.wikipedia.org/wiki/
/// Smith%E2%80%93Waterman_algorithm).
///
/// [2] Serra, J., Serra, X., & Andrzejak, R. G. (2009). Cross recurrence
/// quantification for cover song identification.New Journal of Physics.
///
/// [3] Chen, N., Li, W., & Xiao, H. (2017). Fusing similarity functions for cover
/// song identification. Multimedia Tools and Applications.
#[allow(dead_code)]
pub struct CoverSongSimilarity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CoverSongSimilarity<'a, crate::Initialized> {
    /// Sets the `alignmentType` parameter.
    ///
    /// choose either one of the given local-alignment constraints for smith-waterman
    /// algorithm as described in [2] or [3] respectively.
    pub fn alignment_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("alignmentType", value)?;
        Ok(self)
    }
    /// Sets the `distanceType` parameter.
    ///
    /// choose the type of distance. By default the algorithm outputs a asymmetric
    /// distance which is obtained by normalising the maximum score in the alignment
    /// score matrix with length of reference song
    pub fn distance_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("distanceType", value)?;
        Ok(self)
    }
    /// Sets the `disOnset` parameter.
    ///
    /// penalty for disruption onset
    pub fn dis_onset(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("disOnset", value)?;
        Ok(self)
    }
    /// Sets the `disExtension` parameter.
    ///
    /// penalty for disruption extension
    pub fn dis_extension(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("disExtension", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CoverSongSimilarity<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CoverSongSimilarity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CoverSongSimilarity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `input_array`:  a 2D binary cross-similarity matrix between two audio chroma
    /// vectors (query vs reference song) (refer 'ChromaCrossSimilarity' algorithm').
    pub fn compute(
        &mut self,
        input_array: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<CoverSongSimilarityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("input_array", input_array)?;
        Ok(CoverSongSimilarityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for CoverSongSimilarity<'a, crate::Initialized> {
    type Output = CoverSongSimilarity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CoverSongSimilarity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CoverSongSimilarityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CoverSongSimilarityResult<'algorithm, 'result> {
    /// Get the `distance` output from the computation result.
    ///
    /// # Description
    ///
    /// cover song similarity distance between the query and reference song from
    /// the input similarity matrix. Either 'asymmetric' (as described in [2]) or
    /// 'symmetric' (maximum score in the alignment score matrix).
    pub fn distance(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("distance")?)
    }
    /// Get the `scoreMatrix` output from the computation result.
    ///
    /// # Description
    ///
    /// a 2D smith-waterman alignment score matrix from the input binary cross-
    /// similarity matrix
    pub fn score_matrix(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("scoreMatrix")?)
    }
}
