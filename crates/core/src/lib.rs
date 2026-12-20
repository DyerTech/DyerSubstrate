//! DyerSubstrateOS foundational compute primitives.
//!
//! This crate deliberately implements a small, validated foundation. It does
//! not claim accelerator execution, automatic differentiation, quantization,
//! sparse kernels, or a hardware abstraction layer.

#![forbid(unsafe_code)]

use std::fmt;

pub const MAX_TENSOR_RANK: usize = 32;
pub const MAX_TENSOR_ELEMENTS: usize = 16_777_216;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoreError {
    RankTooLarge { actual: usize, maximum: usize },
    ZeroDimension,
    ShapeOverflow,
    TensorTooLarge { elements: usize, maximum: usize },
    TensorSizeMismatch { expected: usize, actual: usize },
    InputCountMismatch { expected: usize, actual: usize },
    InputShapeMismatch { index: usize },
    ShapeMismatch,
    MatmulRequiresMatrices,
    MatmulDimensionMismatch { left: usize, right: usize },
    NumericalOverflow,
    InvalidValueReference,
    InvalidGraphOutput,
    InvalidNodeShape,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RankTooLarge { actual, maximum } => write!(f, "tensor rank {actual} exceeds maximum {maximum}"),
            Self::ZeroDimension => write!(f, "tensor dimensions must be non-zero"),
            Self::ShapeOverflow => write!(f, "tensor element count overflows usize"),
            Self::TensorTooLarge { elements, maximum } => write!(f, "tensor has {elements} elements; maximum is {maximum}"),
            Self::TensorSizeMismatch { expected, actual } => write!(f, "tensor data length {actual} does not match shape element count {expected}"),
            Self::InputCountMismatch { expected, actual } => write!(f, "compute graph expected {expected} inputs, received {actual}"),
            Self::InputShapeMismatch { index } => write!(f, "compute graph input {index} has an unexpected shape"),
            Self::ShapeMismatch => write!(f, "tensor shapes are incompatible"),
            Self::MatmulRequiresMatrices => write!(f, "matrix multiplication requires rank-2 tensors"),
            Self::MatmulDimensionMismatch { left, right } => write!(f, "matrix inner dimensions differ: {left} != {right}"),
            Self::NumericalOverflow => write!(f, "tensor operation produced a non-finite result"),
            Self::InvalidValueReference => write!(f, "compute graph contains a forward or unknown value reference"),
            Self::InvalidGraphOutput => write!(f, "compute graph must expose at least one valid output"),
            Self::InvalidNodeShape => write!(f, "stored graph node shape does not match inferred shape"),
        }
    }
}

impl std::error::Error for CoreError {}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Shape {
    dimensions: Vec<usize>,
    elements: usize,
}

impl Shape {
    /// Creates a shape. An empty dimension vector represents a scalar.
    pub fn new(dimensions: impl Into<Vec<usize>>) -> Result<Self, CoreError> {
        let dimensions = dimensions.into();
        if dimensions.len() > MAX_TENSOR_RANK {
            return Err(CoreError::RankTooLarge { actual: dimensions.len(), maximum: MAX_TENSOR_RANK });
        }
        if dimensions.contains(&0) {
            return Err(CoreError::ZeroDimension);
        }
        let elements = dimensions.iter().try_fold(1usize, |n, &d| n.checked_mul(d))
            .ok_or(CoreError::ShapeOverflow)?;
        if elements > MAX_TENSOR_ELEMENTS {
            return Err(CoreError::TensorTooLarge { elements, maximum: MAX_TENSOR_ELEMENTS });
        }
        Ok(Self { dimensions, elements })
    }

    pub fn scalar() -> Self { Self { dimensions: Vec::new(), elements: 1 } }
    pub fn dimensions(&self) -> &[usize] { &self.dimensions }
    pub fn rank(&self) -> usize { self.dimensions.len() }
    pub fn elements(&self) -> usize { self.elements }
    pub fn is_scalar(&self) -> bool { self.dimensions.is_empty() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tensor {
    shape: Shape,
    data: Vec<f32>,
}

impl Tensor {
    pub fn new(shape: Shape, data: Vec<f32>) -> Result<Self, CoreError> {
        if data.len() != shape.elements() {
            return Err(CoreError::TensorSizeMismatch { expected: shape.elements(), actual: data.len() });
        }
        Ok(Self { shape, data })
    }

    pub fn zeros(shape: Shape) -> Self {
        Self { data: vec![0.0; shape.elements()], shape }
    }

    pub fn shape(&self) -> &Shape { &self.shape }
    pub fn data(&self) -> &[f32] { &self.data }

    pub fn add(&self, other: &Self) -> Result<Self, CoreError> {
        if self.shape != other.shape { return Err(CoreError::ShapeMismatch); }
        let data = self.data.iter().zip(&other.data).map(|(a, b)| a + b).collect::<Vec<_>>();
        if data.iter().any(|v| !v.is_finite()) { return Err(CoreError::NumericalOverflow); }
        Self::new(self.shape.clone(), data)
    }

    pub fn relu(&self) -> Self {
        Self { shape: self.shape.clone(), data: self.data.iter().map(|v| v.max(0.0)).collect() }
    }

    pub fn matmul(&self, other: &Self) -> Result<Self, CoreError> {
        if self.shape.rank() != 2 || other.shape.rank() != 2 {
            return Err(CoreError::MatmulRequiresMatrices);
        }
        let [rows, inner] = [self.shape.dimensions[0], self.shape.dimensions[1]];
        let [other_inner, columns] = [other.shape.dimensions[0], other.shape.dimensions[1]];
        if inner != other_inner {
            return Err(CoreError::MatmulDimensionMismatch { left: inner, right: other_inner });
        }
        let shape = Shape::new(vec![rows, columns])?;
        let mut output = vec![0.0f32; shape.elements()];
        for row in 0..rows {
            for col in 0..columns {
                let mut sum = 0.0f32;
                for k in 0..inner {
                    sum += self.data[row * inner + k] * other.data[k * columns + col];
                }
                if !sum.is_finite() { return Err(CoreError::NumericalOverflow); }
                output[row * columns + col] = sum;
            }
        }
        Self::new(shape, output)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ValueRef {
    Input(usize),
    Node(usize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphOp {
    Add { left: ValueRef, right: ValueRef },
    MatMul { left: ValueRef, right: ValueRef },
    Relu { input: ValueRef },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphNode {
    pub op: GraphOp,
    pub output_shape: Shape,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ComputeGraph {
    inputs: Vec<Shape>,
    nodes: Vec<GraphNode>,
    outputs: Vec<ValueRef>,
}

impl ComputeGraph {
    pub fn new() -> Self { Self::default() }

    pub fn add_input(&mut self, shape: Shape) -> ValueRef {
        let id = self.inputs.len();
        self.inputs.push(shape);
        ValueRef::Input(id)
    }

    pub fn add_node(&mut self, op: GraphOp) -> Result<ValueRef, CoreError> {
        let shape = self.infer_op_shape(&op)?;
        let id = self.nodes.len();
        self.nodes.push(GraphNode { op, output_shape: shape });
        Ok(ValueRef::Node(id))
    }

    pub fn set_outputs(&mut self, outputs: Vec<ValueRef>) -> Result<(), CoreError> {
        if outputs.is_empty() || outputs.iter().any(|v| self.value_shape(*v).is_err()) {
            return Err(CoreError::InvalidGraphOutput);
        }
        self.outputs = outputs;
        Ok(())
    }

    pub fn inputs(&self) -> &[Shape] { &self.inputs }
    pub fn nodes(&self) -> &[GraphNode] { &self.nodes }
    pub fn outputs(&self) -> &[ValueRef] { &self.outputs }

    /// Executes the validated graph using the deterministic f32 CPU reference kernels.
    pub fn execute(&self, inputs: &[Tensor]) -> Result<Vec<Tensor>, CoreError> {
        self.validate()?;
        if inputs.len() != self.inputs.len() {
            return Err(CoreError::InputCountMismatch { expected: self.inputs.len(), actual: inputs.len() });
        }
        for (index, (tensor, expected)) in inputs.iter().zip(&self.inputs).enumerate() {
            if tensor.shape() != expected {
                return Err(CoreError::InputShapeMismatch { index });
            }
        }
        let mut values = inputs.to_vec();
        for node in &self.nodes {
            let output = match &node.op {
                GraphOp::Add { left, right } => self.resolve_tensor(&values, *left)?.add(self.resolve_tensor(&values, *right)?)?,
                GraphOp::MatMul { left, right } => self.resolve_tensor(&values, *left)?.matmul(self.resolve_tensor(&values, *right)?)?,
                GraphOp::Relu { input } => self.resolve_tensor(&values, *input)?.relu(),
            };
            if output.shape() != &node.output_shape {
                return Err(CoreError::InvalidNodeShape);
            }
            values.push(output);
        }
        self.outputs.iter().map(|value| self.resolve_tensor(&values, *value).cloned()).collect()
    }

    fn resolve_tensor<'a>(&self, values: &'a [Tensor], value: ValueRef) -> Result<&'a Tensor, CoreError> {
        let index = match value {
            ValueRef::Input(id) => id,
            ValueRef::Node(id) => self.inputs.len().checked_add(id).ok_or(CoreError::InvalidValueReference)?,
        };
        values.get(index).ok_or(CoreError::InvalidValueReference)
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        for (index, node) in self.nodes.iter().enumerate() {
            let inferred = self.infer_op_shape_at(&node.op, index)?;
            if inferred != node.output_shape { return Err(CoreError::InvalidNodeShape); }
        }
        if self.outputs.is_empty() || self.outputs.iter().any(|v| self.value_shape(*v).is_err()) {
            return Err(CoreError::InvalidGraphOutput);
        }
        Ok(())
    }

    fn infer_op_shape(&self, op: &GraphOp) -> Result<Shape, CoreError> {
        self.infer_op_shape_at(op, self.nodes.len())
    }

    fn infer_op_shape_at(&self, op: &GraphOp, node_limit: usize) -> Result<Shape, CoreError> {
        let shape_of = |value: ValueRef| -> Result<&Shape, CoreError> {
            match value {
                ValueRef::Input(id) => self.inputs.get(id).ok_or(CoreError::InvalidValueReference),
                ValueRef::Node(id) if id < node_limit => self.nodes.get(id).map(|n| &n.output_shape).ok_or(CoreError::InvalidValueReference),
                ValueRef::Node(_) => Err(CoreError::InvalidValueReference),
            }
        };
        match op {
            GraphOp::Add { left, right } => {
                let a = shape_of(*left)?;
                let b = shape_of(*right)?;
                if a != b { return Err(CoreError::ShapeMismatch); }
                Ok(a.clone())
            }
            GraphOp::MatMul { left, right } => {
                let a = shape_of(*left)?;
                let b = shape_of(*right)?;
                if a.rank() != 2 || b.rank() != 2 { return Err(CoreError::MatmulRequiresMatrices); }
                if a.dimensions[1] != b.dimensions[0] {
                    return Err(CoreError::MatmulDimensionMismatch { left: a.dimensions[1], right: b.dimensions[0] });
                }
                Shape::new(vec![a.dimensions[0], b.dimensions[1]])
            }
            GraphOp::Relu { input } => Ok(shape_of(*input)?.clone()),
        }
    }

    fn value_shape(&self, value: ValueRef) -> Result<&Shape, CoreError> {
        match value {
            ValueRef::Input(id) => self.inputs.get(id).ok_or(CoreError::InvalidValueReference),
            ValueRef::Node(id) => self.nodes.get(id).map(|n| &n.output_shape).ok_or(CoreError::InvalidValueReference),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_shape_has_one_element() {
        assert_eq!(Shape::scalar().elements(), 1);
    }

    #[test]
    fn rejects_zero_dimension() {
        assert_eq!(Shape::new(vec![2, 0]), Err(CoreError::ZeroDimension));
    }

    #[test]
    fn rejects_rank_above_limit() {
        assert!(matches!(Shape::new(vec![1; MAX_TENSOR_RANK + 1]), Err(CoreError::RankTooLarge { .. })));
    }

    #[test]
    fn rejects_element_count_overflow_or_limit() {
        assert!(Shape::new(vec![MAX_TENSOR_ELEMENTS, 2]).is_err());
    }

    #[test]
    fn tensor_constructor_checks_element_count() {
        let shape = Shape::new(vec![2, 2]).unwrap();
        assert!(matches!(Tensor::new(shape, vec![1.0]), Err(CoreError::TensorSizeMismatch { .. })));
    }

    #[test]
    fn tensor_addition_is_shape_checked() {
        let shape = Shape::new(vec![2]).unwrap();
        let a = Tensor::new(shape.clone(), vec![1.0, 2.0]).unwrap();
        let b = Tensor::new(shape, vec![3.0, 4.0]).unwrap();
        assert_eq!(a.add(&b).unwrap().data(), &[4.0, 6.0]);
    }

    #[test]
    fn tensor_addition_rejects_overflow() {
        let shape = Shape::new(vec![1]).unwrap();
        let a = Tensor::new(shape.clone(), vec![f32::MAX]).unwrap();
        let b = Tensor::new(shape, vec![f32::MAX]).unwrap();
        assert_eq!(a.add(&b), Err(CoreError::NumericalOverflow));
    }

    #[test]
    fn matrix_multiplication_is_correct() {
        let a = Tensor::new(Shape::new(vec![2, 2]).unwrap(), vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let b = Tensor::new(Shape::new(vec![2, 1]).unwrap(), vec![2.0, 1.0]).unwrap();
        assert_eq!(a.matmul(&b).unwrap().data(), &[4.0, 10.0]);
    }

    #[test]
    fn graph_rejects_forward_references() {
        let mut graph = ComputeGraph::new();
        graph.add_input(Shape::new(vec![2, 2]).unwrap());
        assert_eq!(graph.add_node(GraphOp::Relu { input: ValueRef::Node(0) }), Err(CoreError::InvalidValueReference));
    }

    #[test]
    fn graph_infers_and_validates_node_shapes() {
        let mut graph = ComputeGraph::new();
        let a = graph.add_input(Shape::new(vec![2, 2]).unwrap());
        let b = graph.add_input(Shape::new(vec![2, 1]).unwrap());
        let out = graph.add_node(GraphOp::MatMul { left: a, right: b }).unwrap();
        graph.set_outputs(vec![out]).unwrap();
        assert!(graph.validate().is_ok());
    }

    #[test]
    fn graph_executes_matmul_and_relu_on_cpu_reference_backend() {
        let mut graph = ComputeGraph::new();
        let left = graph.add_input(Shape::new(vec![2, 2]).unwrap());
        let right = graph.add_input(Shape::new(vec![2, 1]).unwrap());
        let product = graph.add_node(GraphOp::MatMul { left, right }).unwrap();
        let activated = graph.add_node(GraphOp::Relu { input: product }).unwrap();
        graph.set_outputs(vec![activated]).unwrap();
        let inputs = [
            Tensor::new(Shape::new(vec![2, 2]).unwrap(), vec![1.0, 2.0, 3.0, 4.0]).unwrap(),
            Tensor::new(Shape::new(vec![2, 1]).unwrap(), vec![2.0, 1.0]).unwrap(),
        ];
        let outputs = graph.execute(&inputs).unwrap();
        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0].data(), &[4.0, 10.0]);
    }

    #[test]
    fn graph_execution_rejects_wrong_input_shape() {
        let mut graph = ComputeGraph::new();
        let input = graph.add_input(Shape::new(vec![2]).unwrap());
        graph.set_outputs(vec![input]).unwrap();
        let wrong = Tensor::new(Shape::new(vec![3]).unwrap(), vec![1.0, 2.0, 3.0]).unwrap();
        assert_eq!(graph.execute(&[wrong]), Err(CoreError::InputShapeMismatch { index: 0 }));
    }

    #[test]
    fn graph_requires_outputs() {
        let mut graph = ComputeGraph::new();
        graph.add_input(Shape::scalar());
        assert_eq!(graph.validate(), Err(CoreError::InvalidGraphOutput));
    }
}
