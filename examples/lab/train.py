"""Optional regeneration of the small two-input least-squares teaching model."""
from pathlib import Path
import base64
import numpy as np
import onnx
from onnx import helper as h,TensorProto as T

x=np.array([[2,0],[0,2],[10,8],[8,14]],dtype=float)
y=np.array([1,1,9,11],dtype=float)
weight=np.linalg.lstsq(x,y,rcond=None)[0].astype("float32")
graph=h.make_graph([h.make_node("MatMul",["pair","weights"],["mean"])],"classroom",
    [h.make_tensor_value_info("pair",T.FLOAT,[1,2])],
    [h.make_tensor_value_info("mean",T.FLOAT,[1,1])],
    [h.make_tensor("weights",T.FLOAT,[2,1],weight)])
model=h.make_model(graph,opset_imports=[h.make_opsetid("",13)],ir_version=8)
onnx.checker.check_model(model)
Path(__file__).with_name("mean.onnx.b64").write_bytes(base64.b64encode(model.SerializeToString())+b"\n")
