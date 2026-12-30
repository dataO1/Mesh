/// This algorithm segments audio using the Bayesian Information Criterion given
/// a matrix of frame features. The algorithm searches homogeneous segments for
/// which the feature vectors have the same probability distribution based on the
/// implementation in [1]. The input matrix is assumed to have features along dim1
/// (horizontal) while frames along dim2 (vertical).
///
/// The segmentation is done in three phases: coarse segmentation, fine segmentation
/// and segment validation. The first phase uses parameters 'size1' and 'inc1' to
/// perform BIC segmentation. The second phase uses parameters 'size2' and 'inc2'
/// to perform a local search for segmentation around the segmentation done by the
/// first phase. Finally, the validation phase verifies that BIC differentials at
/// segmentation points are positive as well as filters out any segments that are
/// smaller than 'minLength'.
///
/// Because this algorithm takes as input feature vectors of frames, all units
/// are in terms of frames. For example, if a 44100Hz audio signal is segmented
/// as [0, 99, 199] with a frame size of 1024 and a hopsize of 512, this means,
/// in the time domain, that the audio signal is segmented at [0s, 99*512/44100s,
/// 199*512/44100s].
///
/// An exception is thrown if the input only contains one frame of features (i.e.
/// second dimension is less than 2).
///
/// References:
///   [1] Audioseg, http://audioseg.gforge.inria.fr
///
///   [2] G. Gravier, M. Betser, and M. Ben, Audio Segmentation Toolkit,
///   release 1.2, 2010. Available online:
///   https://gforge.inria.fr/frs/download.php/25187/audioseg-1.2.pdf
#[allow(dead_code)]
pub struct SBic<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SBic<'a, crate::Initialized> {
    /// Sets the `cpw` parameter.
    ///
    /// complexity penalty weight
    pub fn cpw(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cpw", value)?;
        Ok(self)
    }
    /// Sets the `inc2` parameter.
    ///
    /// second pass increment [frames]
    pub fn inc_2(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inc2", value)?;
        Ok(self)
    }
    /// Sets the `minLength` parameter.
    ///
    /// minimum length of a segment [frames]
    pub fn min_length(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minLength", value)?;
        Ok(self)
    }
    /// Sets the `size2` parameter.
    ///
    /// second pass window size [frames]
    pub fn size_2(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size2", value)?;
        Ok(self)
    }
    /// Sets the `inc1` parameter.
    ///
    /// first pass increment [frames]
    pub fn inc_1(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inc1", value)?;
        Ok(self)
    }
    /// Sets the `size1` parameter.
    ///
    /// first pass window size [frames]
    pub fn size_1(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size1", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<SBic<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(SBic {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SBic<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `features`: extracted features matrix (rows represent features, and columns
    /// represent frames of audio)
    pub fn compute(
        &mut self,
        features: impl crate::data::TryIntoDataContainer<crate::phantom::MatrixFloat>,
    ) -> Result<SBicResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("features", features)?;
        Ok(SBicResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for SBic<'a, crate::Initialized> {
    type Output = SBic<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SBic")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SBicResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SBicResult<'algorithm, 'result> {
    /// Get the `segmentation` output from the computation result.
    ///
    /// # Description
    ///
    /// a list of frame indices that indicate where a segment of audio begins/ends (the
    /// indices of the first and last frame are also added to the list at the beginning
    /// and end, respectively)
    pub fn segmentation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("segmentation")?)
    }
}
