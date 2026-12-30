/// This algorithm applies windowing to an audio signal. It optionally applies zero-
/// phase windowing and optionally adds zero-padding. The resulting windowed frame
/// size is equal to the incoming frame size plus the number of padded zeros. By
/// default, the available windows are normalized (to have an area of 1) and then
/// scaled by a factor of 2.
///
/// The parameter constantsDecimals allows choosing the number of decimals used
/// in the constants for the formulation of the Hamming and Blackman-Harris
/// windows, which allows replicating alternative windowing implementations.
/// For example, setting type='hamming', constantsDecimals=2, normalized=False,
/// and zeroPhase=False results in a Hamming window similar to the default SciPy
/// implementation [3].
///
/// An exception is thrown if the size of the frame is less than 2.
///
/// References:
///   [1] F. J. Harris, "On the use of windows for harmonic analysis with the
///   discrete Fourier transform, Proceedings of the IEEE, vol. 66, no. 1,
///   pp. 51-83, Jan. 1978
///
///   [2] Window function - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Window_function
///
///   [3] Hamming window - SciPy documentation,
///   https://docs.scipy.org/doc/scipy/reference/generated/
/// scipy.signal.windows.hamming.html
#[allow(dead_code)]
pub struct Windowing<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Windowing<'a, crate::Initialized> {
    /// Sets the `normalized` parameter.
    ///
    /// a boolean value to specify whether to normalize windows (to have an area of 1)
    /// and then scale by a factor of 2
    pub fn normalized(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalized", value)?;
        Ok(self)
    }
    /// Sets the `zeroPadding` parameter.
    ///
    /// the size of the zero-padding
    pub fn zero_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("zeroPadding", value)?;
        Ok(self)
    }
    /// Sets the `size` parameter.
    ///
    /// the window size
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Sets the `constantsDecimals` parameter.
    ///
    /// number of decimals considered in the constants for the formulation of the
    /// hamming and blackmanharris* windows
    pub fn constants_decimals(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("constantsDecimals", value)?;
        Ok(self)
    }
    /// Sets the `symmetric` parameter.
    ///
    /// whether to create a symmetric or asymmetric window as implemented in SciPy
    pub fn symmetric(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("symmetric", value)?;
        Ok(self)
    }
    /// Sets the `splitPadding` parameter.
    ///
    /// whether to split the padding to the edges of the signal (_/\_) or to add it to
    /// the right (/\__). This option is ignored when zeroPhase (\__/) is true
    pub fn split_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("splitPadding", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// the window type
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Sets the `zeroPhase` parameter.
    ///
    /// a boolean value that enables zero-phase windowing
    pub fn zero_phase(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("zeroPhase", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Windowing<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Windowing {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Windowing<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<WindowingResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(WindowingResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Windowing<'a, crate::Initialized> {
    type Output = Windowing<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Windowing")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct WindowingResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> WindowingResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the windowed audio frame
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
